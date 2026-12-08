package watcher

import (
	"context"
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"syscall"
	"time"
)

type Watcher struct {
	Config Config
	Log    io.Writer
}

type session struct {
	Watcher
	linearAPI
	store
	mcp  *mcpClient
	run  *Run
	lock *os.File
}

func (w Watcher) connect(ctx context.Context) (session, error) {
	s := session{Watcher: w}
	s.store = openStore(w.Config.Store)
	if err := s.store.Ping(ctx).Err(); err != nil {
		s.store.Close()
		return s, fmt.Errorf("connect to Valkey at %s: %w", w.Config.Store, err)
	}
	return s, nil
}

func (s *session) connectLinear(ctx context.Context, route Route) error {
	if s.Config.LinearAuth == "mcp" {
		mcp, err := startMCP(ctx, s.Config, route.Decision.APIKeyEnv, s.Log)
		if err != nil {
			return err
		}
		s.mcp = mcp
		s.linearAPI = &linearMCP{mcpClient: mcp, statuses: make(map[string]map[string]mcpEntity), relations: make(map[string][]Dependency)}
	} else {
		client, err := newLinearClient(s.Config)
		if err != nil {
			return err
		}
		s.linearAPI = &client
	}
	return nil
}

func (s *session) close() {
	if s.mcp != nil {
		s.mcp.close()
	}
	s.store.Close()
}

func (w Watcher) Watch(ctx context.Context, name string) error {
	route, ok := w.Config.Routes[name]
	if !ok {
		return fmt.Errorf("unknown route %q", name)
	}
	if _, err := route.Decision.key(); err != nil {
		return err
	}
	if route.Mode == "deliver" {
		for _, file := range []string{
			route.Checkout, filepath.Join(w.Config.Dstack, "skills/dstack/dstack-operator/SKILL.md"),
			filepath.Join(w.Config.Dstack, "skills/dstack/dstack-review/SKILL.md"),
		} {
			if _, err := os.Stat(file); err != nil {
				return err
			}
		}
	}
	s, err := w.connect(ctx)
	if err != nil {
		return err
	}
	defer s.close()
	if err := s.connectLinear(ctx, route); err != nil {
		return err
	}
	if route.Mode == "evaluate" {
		route.Updates = nil
	}
	route, err = resolveRoute(ctx, s.linearAPI, route)
	if err != nil {
		return fmt.Errorf("route %s: %w", name, err)
	}
	if err := s.validateUpdates(ctx, route); err != nil {
		return err
	}
	fmt.Fprintf(w.Log, "Waiting for one eligible issue on %s (%s)\n", name, route.Mode)
	for {
		err := s.candidates(ctx, route, func(id string) (bool, error) {
			return s.tryClaim(ctx, name, route, id)
		})
		if err != nil {
			return err
		}
		if s.run != nil {
			defer s.lock.Close()
			return s.execute(ctx)
		}
		timer := time.NewTimer(w.Config.PollInterval)
		select {
		case <-ctx.Done():
			timer.Stop()
			return ctx.Err()
		case <-timer.C:
		}
	}
}

func (s *session) tryClaim(ctx context.Context, name string, route Route, id string) (bool, error) {
	lock, err := lockRun(id)
	if errors.Is(err, syscall.EWOULDBLOCK) {
		return false, nil
	}
	if err != nil {
		return false, err
	}
	defer func() {
		if s.lock != lock {
			lock.Close()
		}
	}()
	exists, err := s.store.Exists(ctx, runKey(runID(route.Mode, id))).Result()
	if err != nil || exists != 0 {
		return false, err
	}
	issue, err := s.issue(ctx, id)
	if err != nil {
		return false, err
	}
	if !slices.Contains(route.Statuses, issue.State.ID) || !issue.matches(route, issue.State.ID) {
		return false, nil
	}
	run := &Run{
		Issue:     issue,
		RouteName: name,
		Route:     route,
		Status:    issue.State.ID,
		Worktree:  filepath.Join(s.Config.Worktrees, id),
	}
	claimed, err := s.store.claim(ctx, run)
	if err != nil {
		return false, fmt.Errorf("claim %s: %w", run.id(), err)
	}
	if claimed {
		s.run, s.lock = run, lock
	}
	return claimed, nil
}

func (w Watcher) Resume(ctx context.Context, id string) error {
	issueID := strings.TrimPrefix(id, "eval-")
	if !entityID.MatchString(issueID) {
		return fmt.Errorf("invalid run ID")
	}
	lock, err := lockRun(issueID)
	if errors.Is(err, syscall.EWOULDBLOCK) {
		return fmt.Errorf("run %s is still active", id)
	}
	if err != nil {
		return err
	}
	defer lock.Close()
	s, err := w.connect(ctx)
	if err != nil {
		return err
	}
	defer s.close()
	s.lock = lock
	s.run, err = s.store.load(ctx, id)
	if err != nil {
		return err
	}
	if s.run.Done {
		s.report()
		return nil
	}
	s.run.Route.Decision, err = s.run.Route.decisionConfig(w.Config.DecisionsEndpoint)
	if err != nil {
		return err
	}
	if err := s.connectLinear(ctx, s.run.Route); err != nil {
		return err
	}
	if err := s.validateUpdates(ctx, s.run.Route); err != nil {
		return err
	}
	return s.execute(ctx)
}

func (s *session) progress(format string, args ...any) {
	fmt.Fprintf(s.Log, "%s · %s\n", s.run.Issue.Identifier, fmt.Sprintf(format, args...))
}

func (s *session) execute(ctx context.Context) error {
	r := s.run
	s.progress("Run %s", r.id())
	err := s.advance(ctx)
	if err != nil {
		if r.PR != "" {
			s.progress("Draft PR: %s", r.PR)
		}
		return fmt.Errorf("%w (resume with run ID %s)", err, r.id())
	}
	s.report()
	return nil
}

var (
	errIssueChanged = errors.New("Linear issue changed after admission")
	errBaseMoved    = errors.New("target base branch advanced; review the task against the new base")
)

func (s *session) advance(ctx context.Context) error {
	r := s.run
	save := func() error { return s.store.save(ctx, r) }
	if r.Outcome != "" {
		return s.finish(ctx, r.Outcome, r.Detail)
	}
	if r.Decision == nil {
		if err := s.refresh(ctx, false); errors.Is(err, errIssueChanged) {
			return s.finish(ctx, "blocked", err.Error())
		} else if err != nil {
			return err
		}
		cfg := r.Route.Decision
		key, err := cfg.key()
		if err != nil {
			return err
		}
		s.progress("Evaluating readiness, complexity and risk with %s (%s)", cfg.Model, cfg.Provider)
		decision, err := evaluate(ctx, cfg, key, r.Issue, r.Route)
		if err != nil {
			return err
		}
		r.Decision = &decision
		if err := save(); err != nil {
			return err
		}
	}
	s.progress("%s", r.Decision.Summary)
	if !r.Decision.Admitted {
		detail := fmt.Sprintf("Needs human triage. %s. Admission requires at least %.0f%% for each passing answer.", r.Decision.Summary, 100*r.Route.MinimumProbability)
		return s.finish(ctx, "triage", detail)
	}
	if r.Route.Mode == "evaluate" {
		return s.finish(ctx, "evaluated", "Admitted in evaluation-only mode")
	}
	d := delivery{cfg: s.Config, run: r, lock: s.lock, log: s.Log}

	// Reconcile the PR before rechecking Linear. Creating a PR and recording its
	// URL are separate operations, and the issue can change between them.
	if r.Candidate != "" && r.Review != nil && r.Review.Status == "ready" {
		pr, err := d.existingPR(ctx)
		if err != nil {
			return err
		}
		if pr != "" {
			return s.published(ctx, pr)
		}
	}
	if err := s.update(ctx, "started", "Admitted by the decision model. "+r.Decision.Summary); errors.Is(err, errIssueChanged) {
		return s.finish(ctx, "blocked", err.Error())
	} else if err != nil {
		return err
	}
	if err := s.refresh(ctx, true); errors.Is(err, errIssueChanged) {
		return s.finish(ctx, "blocked", err.Error())
	} else if err != nil {
		return err
	}
	if err := d.setup(ctx, save); err != nil {
		return err
	}
	if r.Prepared == nil {
		s.progress("Operator running in %s", r.Worktree)
		prepared, err := d.prepare(ctx)
		if err != nil {
			return err
		}
		r.Prepared = &prepared
		if err := save(); err != nil {
			return err
		}
	}
	if r.Prepared.Status == "blocked" {
		return s.finish(ctx, "blocked", r.Prepared.Summary)
	}
	if r.Candidate == "" {
		s.progress("Preparing the candidate commit")
		candidate, err := d.candidate(ctx)
		if errors.Is(err, errNoChanges) {
			return s.finish(ctx, "blocked", err.Error())
		}
		if err != nil {
			return err
		}
		r.Candidate = candidate
		if err := save(); err != nil {
			return err
		}
	}
	if r.Review == nil {
		s.progress("Running independent review")
		review, err := d.review(ctx)
		if err != nil {
			return err
		}
		r.Review = &review
		if err := save(); err != nil {
			return err
		}
	}
	if r.Review.Status == "blocked" {
		return s.finish(ctx, "blocked", r.Review.Summary)
	}
	if err := s.refresh(ctx, true); errors.Is(err, errIssueChanged) {
		return s.finish(ctx, "blocked", err.Error())
	} else if err != nil {
		return err
	}
	s.progress("Publishing draft PR")
	pr, err := d.publish(ctx)
	if errors.Is(err, errBaseMoved) {
		return s.finish(ctx, "blocked", err.Error())
	}
	if err != nil {
		return err
	}
	return s.published(ctx, pr)
}

func (s *session) refresh(ctx context.Context, compare bool) error {
	r := s.run
	current, err := s.issue(ctx, r.Issue.ID)
	if err != nil {
		return err
	}
	if !current.matches(r.Route, r.Status) || current.Team.ID != r.Issue.Team.ID || current.Project.ID != r.Issue.Project.ID {
		return errIssueChanged
	}
	comments, err := s.comments(ctx, r.Issue.ID)
	if err != nil {
		return err
	}
	current.Comments = sourceComments(r.Issue.ID, comments)
	slices.SortFunc(current.Comments, func(a, b Comment) int { return strings.Compare(a.ID, b.ID) })
	current.Dependencies, err = s.dependencies(ctx, r.Issue.ID)
	if err != nil {
		return err
	}
	slices.SortFunc(current.Dependencies, func(a, b Dependency) int { return strings.Compare(a.ID, b.ID) })
	if compare {
		if current.Identifier != r.Issue.Identifier || current.Title != r.Issue.Title ||
			current.Description != r.Issue.Description || current.Parent != r.Issue.Parent ||
			!slices.Equal(current.Comments, r.Issue.Comments) ||
			!slices.Equal(current.Dependencies, r.Issue.Dependencies) {
			return errIssueChanged
		}
		return nil
	}
	r.Issue = current
	return s.store.save(ctx, r)
}

func (s *session) published(ctx context.Context, pr string) error {
	s.run.PR = pr
	s.progress("Draft PR: %s", pr)
	detail := "Draft PR: " + pr + "\n\nVerification:\n- " + strings.Join(s.run.Prepared.Verification, "\n- ")
	return s.finish(ctx, "published", detail)
}

func (s *session) finish(ctx context.Context, outcome, detail string) error {
	r := s.run
	r.Outcome = outcome
	r.Detail = detail
	if err := s.store.save(ctx, r); err != nil {
		return err
	}
	if err := s.update(ctx, outcome, detail); err != nil {
		return err
	}
	r.Done = true
	return s.store.save(ctx, r)
}

func (s *session) update(ctx context.Context, outcome, detail string) error {
	r := s.run
	change := r.Route.Updates[outcome]
	status := change.StatusByTeam[r.Issue.Team.ID]
	if status == "" && !change.Comment {
		return nil
	}
	current, err := s.issue(ctx, r.Issue.ID)
	if err != nil {
		return err
	}
	if current.Team.ID != r.Issue.Team.ID || current.Project.ID != r.Issue.Project.ID || current.ArchivedAt != nil {
		return fmt.Errorf("Linear issue moved or was archived; pending %s update requires reconciliation", outcome)
	}
	if outcome == "started" && (!current.matches(r.Route, current.State.ID) || current.Title != r.Issue.Title ||
		current.Description != r.Issue.Description) {
		return errIssueChanged
	}
	if status != "" {
		if current.State.ID != status {
			if current.State.ID != r.Status {
				return fmt.Errorf("Linear status changed outside the run; pending %s update requires reconciliation", outcome)
			}
			if err := s.move(ctx, r.Issue.ID, status); err != nil {
				return err
			}
		}
		if status != r.Status {
			r.Status = status
			if err := s.store.save(ctx, r); err != nil {
				return err
			}
			s.progress("Linear status updated (%s)", outcome)
		}
	}
	if change.Comment {
		id := commentID(r.Issue.ID, outcome)
		comments, err := s.comments(ctx, r.Issue.ID)
		if err != nil {
			return err
		}
		if !slices.ContainsFunc(comments, func(c Comment) bool {
			return matchesComment(c, id)
		}) {
			body := "Dstack run " + r.id() + " / " + outcome + "\n\n" + detail
			if err := s.comment(ctx, r.Issue.ID, id, body); err != nil {
				return err
			}
			s.progress("Linear comment posted (%s)", outcome)
		}
	}
	return nil
}

func (s *session) report() {
	s.progress("%s", s.run.Detail)
}
