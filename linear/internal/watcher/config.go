package watcher

import (
	"fmt"
	"io"
	"net"
	"net/url"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"time"

	"go.yaml.in/yaml/v3"
)

const (
	linearKey          = "DSTACK_LINEAR_API_KEY"
	linearClientID     = "DSTACK_LINEAR_CLIENT_ID"
	linearClientSecret = "DSTACK_LINEAR_CLIENT_SECRET"
	decisionKey        = "DSTACK_DECISIONS_API_KEY"
)

var (
	entityID   = regexp.MustCompile(`^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$`)
	repoName   = regexp.MustCompile(`^[a-zA-Z0-9_.-]+/[a-zA-Z0-9_.-]+$`)
	branchName = regexp.MustCompile(`^[a-zA-Z0-9][a-zA-Z0-9_./-]*$`)
	envName    = regexp.MustCompile(`^[a-zA-Z_][a-zA-Z0-9_]*$`)
)

type Config struct {
	Store             string
	Dstack            string
	Worktrees         string
	LinearEndpoint    string   `yaml:"linear_endpoint"`
	LinearAuth        string   `yaml:"linear_auth"`
	LinearTokenURL    string   `yaml:"linear_oauth_token_endpoint"`
	LinearScopes      []string `yaml:"linear_oauth_scopes"`
	MCPDir            string
	DecisionsEndpoint string        `yaml:"decisions_endpoint"`
	PollInterval      time.Duration `yaml:"poll_interval"`
	Routes            map[string]Route
}

type Route struct {
	Projects           []string
	Teams              []string
	Statuses           []string
	Labels             []string
	Repo               string
	Checkout           string
	Base               string
	Mode               string
	Harness            string
	Model              string
	Decision           DecisionConfig
	MinimumProbability float64 `yaml:"minimum_probability"`
	Updates            map[string]Update
}

type DecisionConfig struct {
	Provider  string
	Model     string
	Endpoint  string
	APIKeyEnv string `yaml:"api_key_env"`
}

func (r Route) decisionConfig(legacyEndpoint string) (DecisionConfig, error) {
	d := r.Decision
	if d.Provider == "" {
		d.Provider = "openrouter"
	}
	if d.Model == "" {
		d.Model = r.Model
	} else if r.Model != "" && r.Model != d.Model {
		return d, fmt.Errorf("set the model in decision.model or the legacy model field")
	}
	switch d.Provider {
	case "openrouter":
		if d.Endpoint == "" {
			d.Endpoint = legacyEndpoint
		}
		if d.APIKeyEnv == "" {
			d.APIKeyEnv = decisionKey
		}
	case "openai":
		if d.Endpoint == "" {
			d.Endpoint = "https://api.openai.com/v1/chat/completions"
		}
		if d.APIKeyEnv == "" {
			d.APIKeyEnv = decisionKey
		}
	case "openai-compatible":
		// Compatible servers require an explicit endpoint and key source.
	default:
		return d, fmt.Errorf("unsupported decision provider %q", d.Provider)
	}
	if strings.TrimSpace(d.Model) == "" || !envName.MatchString(d.APIKeyEnv) {
		return d, fmt.Errorf("decision.model and a valid decision.api_key_env are required")
	}
	if !validEndpoint(d.Endpoint) {
		return d, fmt.Errorf("decision.endpoint must use HTTPS or loopback HTTP")
	}
	return d, nil
}

func (d DecisionConfig) key() (string, error) {
	key := os.Getenv(d.APIKeyEnv)
	if strings.TrimSpace(key) == "" {
		return "", fmt.Errorf("set %s for decision provider %s", d.APIKeyEnv, d.Provider)
	}
	return key, nil
}

func (c Config) isDecisionKey(name string) bool {
	if name == decisionKey {
		return true
	}
	for _, route := range c.Routes {
		if name == route.Decision.APIKeyEnv {
			return true
		}
	}
	return false
}

type Update struct {
	StatusByTeam map[string]string `yaml:"status_by_team"`
	Comment      bool
}

func LoadConfig(path string) (Config, error) {
	cfg := Config{
		Store:             "127.0.0.1:6379",
		Dstack:            "..",
		Worktrees:         "../../.dstack-linear-worktrees",
		LinearEndpoint:    "https://api.linear.app/graphql",
		LinearAuth:        "api_key",
		LinearTokenURL:    "https://api.linear.app/oauth/token",
		LinearScopes:      []string{"read"},
		DecisionsEndpoint: "https://openrouter.ai/api/alpha/decisions",
		PollInterval:      30 * time.Second,
	}
	file, err := os.Open(path)
	if err != nil {
		return cfg, err
	}
	defer file.Close()
	decoder := yaml.NewDecoder(file)
	decoder.KnownFields(true)
	if err := decoder.Decode(&cfg); err != nil {
		return cfg, err
	}
	var extra any
	if err := decoder.Decode(&extra); err != io.EOF {
		return cfg, fmt.Errorf("expected one YAML document")
	}
	if cfg.PollInterval < time.Second || len(cfg.Routes) == 0 {
		return cfg, fmt.Errorf("poll_interval must be at least 1s and routes must be configured")
	}
	host, _, err := net.SplitHostPort(cfg.Store)
	if err != nil || !loopback(host) {
		return cfg, fmt.Errorf("store must be a localhost address with a port")
	}
	for _, address := range []string{cfg.LinearEndpoint, cfg.LinearTokenURL, cfg.DecisionsEndpoint} {
		if !validEndpoint(address) {
			return cfg, fmt.Errorf("API endpoints must use HTTPS or loopback HTTP")
		}
	}
	switch cfg.LinearAuth {
	case "api_key", "mcp":
	case "oauth":
		if !slices.Contains(cfg.LinearScopes, "read") {
			return cfg, fmt.Errorf("linear_oauth_scopes must include read")
		}
		for _, scope := range cfg.LinearScopes {
			switch scope {
			case "read", "issues:create", "comments:create", "write":
			default:
				return cfg, fmt.Errorf("unsupported Linear OAuth scope %q", scope)
			}
		}
	default:
		return cfg, fmt.Errorf("linear_auth must be mcp, api_key or oauth")
	}
	dir, err := filepath.Abs(filepath.Dir(path))
	if err != nil {
		return cfg, err
	}
	if cfg.Dstack == "" || cfg.Worktrees == "" {
		return cfg, fmt.Errorf("dstack and worktrees paths are required")
	}
	cfg.Dstack = resolve(dir, cfg.Dstack)
	cfg.Worktrees = resolve(dir, cfg.Worktrees)
	cfg.MCPDir = filepath.Join(dir, ".mcp-auth")
	for name, route := range cfg.Routes {
		if err := route.validate(); err != nil {
			return cfg, fmt.Errorf("route %s: %w", name, err)
		}
		route.Decision, err = route.decisionConfig(cfg.DecisionsEndpoint)
		if err != nil {
			return cfg, fmt.Errorf("route %s: %w", name, err)
		}
		if route.Checkout != "" {
			route.Checkout = resolve(dir, route.Checkout)
		}
		cfg.Routes[name] = route
	}
	return cfg, nil
}

func (r Route) validate() error {
	if r.Harness != "" && r.Harness != "pi" && r.Harness != "claude" {
		return fmt.Errorf("harness must be pi or claude")
	}
	if len(r.Projects) == 0 || len(r.Statuses) == 0 {
		return fmt.Errorf("projects and statuses are required")
	}
	for _, values := range [][]string{r.Projects, r.Statuses, r.Teams} {
		for _, value := range values {
			if strings.TrimSpace(value) == "" {
				return fmt.Errorf("project, team, and status selectors cannot be blank")
			}
		}
	}
	for _, id := range r.Labels {
		if !entityID.MatchString(id) {
			return fmt.Errorf("invalid Linear label UUID %q", id)
		}
	}
	if r.Mode != "evaluate" && r.Mode != "deliver" {
		return fmt.Errorf("mode must be evaluate or deliver")
	}
	if r.Mode == "deliver" && (!repoName.MatchString(r.Repo) || r.Checkout == "" ||
		!branchName.MatchString(r.Base) || strings.Contains(r.Base, "..")) {
		return fmt.Errorf("deliver requires repo (owner/name), checkout, and base")
	}
	if !(r.MinimumProbability > 0 && r.MinimumProbability <= 1) {
		return fmt.Errorf("minimum_probability in (0, 1] is required")
	}
	for event, update := range r.Updates {
		switch event {
		case "started", "triage", "blocked", "published":
		default:
			return fmt.Errorf("unknown update event %q", event)
		}
		for team, status := range update.StatusByTeam {
			if strings.TrimSpace(team) == "" || strings.TrimSpace(status) == "" {
				return fmt.Errorf("%s: status_by_team requires a team and status", event)
			}
		}
	}
	return nil
}

func validEndpoint(address string) bool {
	endpoint, err := url.Parse(address)
	return err == nil && endpoint.Hostname() != "" && endpoint.User == nil && endpoint.Fragment == "" &&
		(endpoint.Scheme == "https" || endpoint.Scheme == "http" && loopback(endpoint.Hostname()))
}

func loopback(host string) bool {
	ip := net.ParseIP(host)
	return host == "localhost" || ip != nil && ip.IsLoopback()
}

func resolve(dir, path string) string {
	if filepath.IsAbs(path) {
		return filepath.Clean(path)
	}
	return filepath.Join(dir, path)
}
