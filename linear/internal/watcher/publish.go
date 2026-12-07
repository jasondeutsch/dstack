package watcher

import (
	"context"
	"encoding/json"
	"fmt"
	"os"
	"strings"
)

func (d delivery) existingPR(ctx context.Context) (string, error) {
	output, err := d.output(ctx, d.run.Worktree, "gh", "pr", "list", "--repo", d.run.Route.Repo,
		"--head", d.branch(), "--base", d.run.Route.Base, "--state", "all",
		"--json", "url,headRefOid,isCrossRepository")
	if err != nil {
		return "", err
	}
	var prs []struct {
		URL               string
		HeadRefOid        string
		IsCrossRepository bool
	}
	if err := json.Unmarshal([]byte(output), &prs); err != nil {
		return "", fmt.Errorf("read GitHub PRs: %w", err)
	}
	for _, pr := range prs {
		if pr.IsCrossRepository {
			continue
		}
		if pr.HeadRefOid != d.run.Candidate || !strings.HasPrefix(strings.ToLower(pr.URL), "https://github.com/"+strings.ToLower(d.run.Route.Repo)+"/pull/") {
			return "", fmt.Errorf("an existing PR for %s needs reconciliation: %s", d.branch(), pr.URL)
		}
		return pr.URL, nil
	}
	return "", nil
}

func (d delivery) checkBase(ctx context.Context) error {
	ref := "refs/heads/" + d.run.Route.Base
	output, err := d.git(ctx, "ls-remote", "--exit-code", d.repositoryURL(), ref)
	if err != nil {
		return err
	}
	if !strings.HasPrefix(output, d.run.BaseCommit+"\t") {
		return errBaseMoved
	}
	return nil
}

func (d delivery) publish(ctx context.Context) (string, error) {
	if err := d.verifyCandidate(ctx); err != nil {
		return "", err
	}
	if err := d.checkBase(ctx); err != nil {
		return "", err
	}
	if _, err := d.git(ctx, "push", d.repositoryURL(), d.run.Candidate+":refs/heads/"+d.branch()); err != nil {
		return "", err
	}
	if err := d.checkBase(ctx); err != nil {
		return "", err
	}
	title := d.run.Issue.Identifier + " " + strings.Join(strings.Fields(d.run.Issue.Title), " ")
	titleRunes := []rune(title)
	if len(titleRunes) > 200 {
		title = string(titleRunes[:200])
	}
	body := fmt.Sprintf("Linear issue: %s\n\n## Summary\n\n%s\n\n## Verification\n\n- %s\n\n## Review\n\n%s\n",
		d.run.Issue.URL, d.run.Prepared.Summary, strings.Join(d.run.Prepared.Verification, "\n- "), d.run.Review.Summary)
	bodyFile, err := privateFile("dstack-linear-pr-*.md", []byte(body))
	if err != nil {
		return "", err
	}
	defer os.Remove(bodyFile)
	_, err = d.output(ctx, d.run.Worktree, "gh", "pr", "create", "--draft", "--repo", d.run.Route.Repo, "--base", d.run.Route.Base,
		"--head", d.branch(), "--title", title, "--body-file", bodyFile)
	if err != nil {
		return "", err
	}
	pr, err := d.existingPR(ctx)
	if err == nil && pr == "" {
		return "", fmt.Errorf("GitHub did not return the new PR yet; resume to reconcile")
	}
	return pr, err
}
