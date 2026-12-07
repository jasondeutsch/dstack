package watcher

import (
	"context"
	"fmt"
	"net/url"
	"os"
	"slices"
	"strings"
	"time"
	"unicode"
)

type linearOAuth struct {
	endpoint string
	clientID string
	secret   string
	scopes   []string
	token    string
	renewAt  time.Time
}

func newLinearClient(cfg Config) (linearClient, error) {
	client := linearClient{endpoint: cfg.LinearEndpoint}
	if cfg.LinearAuth == "oauth" {
		id := os.Getenv(linearClientID)
		secret := os.Getenv(linearClientSecret)
		if id == "" || secret == "" {
			return client, fmt.Errorf("set %s and %s for Linear OAuth", linearClientID, linearClientSecret)
		}
		client.oauth = &linearOAuth{
			endpoint: cfg.LinearTokenURL,
			clientID: id,
			secret:   secret,
			scopes:   cfg.LinearScopes,
		}
		return client, nil
	}
	client.key = os.Getenv(linearKey)
	if client.key == "" {
		return client, fmt.Errorf("set %s or configure linear_auth: mcp", linearKey)
	}
	return client, nil
}

func (l *linearClient) authorization(ctx context.Context, rejected string) (string, error) {
	if l.oauth == nil {
		return l.key, nil
	}
	return l.oauth.authorization(ctx, rejected)
}

func (o *linearOAuth) authorization(ctx context.Context, rejected string) (string, error) {
	now := time.Now()
	if o.token != "" && "Bearer "+o.token != rejected && now.Before(o.renewAt) {
		return "Bearer " + o.token, nil
	}
	form := url.Values{
		"grant_type":    {"client_credentials"},
		"client_id":     {o.clientID},
		"client_secret": {o.secret},
		"scope":         {strings.Join(o.scopes, ",")},
	}
	result, err := o.exchange(ctx, form)
	if err != nil {
		return "", err
	}
	o.token = result.Token
	o.renewAt = result.RenewAt
	return "Bearer " + o.token, nil
}

type oauthToken struct {
	Token     string    `json:"access_token"`
	TokenType string    `json:"token_type"`
	Refresh   string    `json:"refresh_token,omitempty"`
	ExpiresIn int64     `json:"expires_in"`
	Scope     string    `json:"scope"`
	RenewAt   time.Time `json:"renew_at"`
}

func (o *linearOAuth) exchange(ctx context.Context, form url.Values) (oauthToken, error) {
	var result oauthToken
	if err := send(ctx, o.endpoint, "", "application/x-www-form-urlencoded", strings.NewReader(form.Encode()), &result); err != nil {
		return result, fmt.Errorf("Linear OAuth token exchange: %w", err)
	}
	if result.Token == "" || strings.ContainsFunc(result.Token, unicode.IsSpace) ||
		!strings.EqualFold(result.TokenType, "Bearer") || result.ExpiresIn < 1 || result.ExpiresIn > 365*24*60*60 {
		return result, fmt.Errorf("Linear OAuth returned an invalid token response")
	}
	if result.Scope != "" {
		granted := strings.FieldsFunc(result.Scope, func(r rune) bool { return r == ',' || unicode.IsSpace(r) })
		for _, scope := range o.scopes {
			if !slices.Contains(granted, scope) {
				return result, fmt.Errorf("Linear OAuth did not grant the %s scope", scope)
			}
		}
	}
	lifetime := time.Duration(result.ExpiresIn) * time.Second
	result.RenewAt = time.Now().Add(lifetime - min(time.Minute, lifetime/10))
	return result, nil
}

func (o *linearOAuth) validateUpdates(route Route) error {
	if route.Mode != "deliver" || slices.Contains(o.scopes, "write") {
		return nil
	}
	for _, update := range route.Updates {
		if len(update.StatusByTeam) != 0 && !slices.Contains(o.scopes, "issues:create") {
			return fmt.Errorf("Linear status changes require issues:create in linear_oauth_scopes")
		}
		if update.Comment && !slices.Contains(o.scopes, "comments:create") {
			return fmt.Errorf("Linear comments require comments:create in linear_oauth_scopes")
		}
	}
	return nil
}
