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
	Model              string
	MinimumProbability float64 `yaml:"minimum_probability"`
	Updates            map[string]Update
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
		endpoint, err := url.Parse(address)
		if err != nil || endpoint.Hostname() == "" || endpoint.User != nil ||
			(endpoint.Scheme != "https" && !(endpoint.Scheme == "http" && loopback(endpoint.Hostname()))) {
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
		if route.Checkout != "" {
			route.Checkout = resolve(dir, route.Checkout)
		}
		cfg.Routes[name] = route
	}
	return cfg, nil
}

func (r Route) validate() error {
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
	if r.Model == "" || !(r.MinimumProbability > 0 && r.MinimumProbability <= 1) {
		return fmt.Errorf("model and minimum_probability in (0, 1] are required")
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
