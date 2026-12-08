package watcher

import (
	"context"
	"encoding/json"
	"fmt"
	"slices"
	"strings"
)

type linearAPI interface {
	linearCatalog
	validateUpdates(context.Context, Route) error
	candidates(context.Context, Route, func(string) (bool, error)) error
	issue(context.Context, string) (Issue, error)
	comments(context.Context, string) ([]Comment, error)
	dependencies(context.Context, string) ([]Dependency, error)
	move(context.Context, string, string) error
	comment(context.Context, string, string, string) error
}

type linearMCP struct {
	*mcpClient
	route     Route
	statuses  map[string]map[string]mcpEntity
	relations map[string][]Dependency
}

type mcpEntity struct {
	ID   string `json:"id"`
	Name string `json:"name"`
	Type string `json:"type"`
}

func (e *mcpEntity) UnmarshalJSON(data []byte) error {
	if len(data) > 0 && data[0] == '"' {
		var value string
		if err := json.Unmarshal(data, &value); err != nil {
			return err
		}
		if entityID.MatchString(value) {
			e.ID = value
		} else {
			e.Name = value
		}
		return nil
	}
	type object mcpEntity
	return json.Unmarshal(data, (*object)(e))
}

type mcpIssue struct {
	ID, Identifier, Title, Description, URL        string
	ArchivedAt                                     *string
	Team, Project, State, Status                   mcpEntity
	TeamID, ProjectID, StateID, StatusID, ParentID string
	Labels                                         []mcpEntity
	LabelIDs                                       []string
	Parent                                         *mcpIssue
	Relations                                      struct {
		BlockedBy []mcpIssue `json:"blockedBy"`
	}
}

type mcpPage struct {
	Issues             *[]mcpIssue
	Labels             []mcpEntity
	Nodes              []mcpEntity
	HasNextPage        bool
	Cursor, NextCursor string
}

func (m *linearMCP) validateUpdates(_ context.Context, route Route) error {
	m.route = route
	for _, tool := range []string{"list_issues", "get_issue", "list_comments"} {
		if _, ok := m.tools[tool]; !ok {
			return fmt.Errorf("Linear MCP is missing %s for this authorization", tool)
		}
	}
	for _, update := range route.Updates {
		if update.Comment && m.commentTool() == "" {
			return fmt.Errorf("Linear MCP authorization does not expose comment creation")
		}
		if len(update.StatusByTeam) > 0 {
			if _, ok := m.tools["save_issue"]; !ok {
				return fmt.Errorf("Linear MCP authorization does not expose issue updates")
			}
		}
		for team, status := range update.StatusByTeam {
			states, err := m.teamStatuses(team)
			if err != nil {
				return err
			}
			if _, ok := states[status]; !ok {
				return fmt.Errorf("Linear status %s does not belong to team %s", status, team)
			}
		}
	}
	return nil
}

func (m *linearMCP) candidates(_ context.Context, route Route, visit func(string) (bool, error)) error {
	seen := make(map[string]bool)
	for _, project := range route.Projects {
		for _, status := range route.Statuses {
			args := map[string]any{"project": project, "state": status, "limit": 50}
			for {
				var page mcpPage
				if err := m.call("list_issues", args, &page); err != nil {
					return err
				}
				if page.Issues == nil {
					return fmt.Errorf("Linear MCP returned no issue list")
				}
				for _, issue := range *page.Issues {
					if !entityID.MatchString(issue.ID) {
						return fmt.Errorf("Linear MCP returned an invalid issue ID")
					}
					if seen[issue.ID] {
						continue
					}
					seen[issue.ID] = true
					stop, err := visit(issue.ID)
					if stop || err != nil {
						return err
					}
				}
				more, err := mcpNext(page, args)
				if err != nil {
					return err
				}
				if !more {
					break
				}
			}
		}
	}
	return nil
}

func mcpNext(page mcpPage, args map[string]any) (bool, error) {
	cursor := firstValue(page.NextCursor, page.Cursor)
	if !page.HasNextPage && page.NextCursor == "" {
		return false, nil
	}
	if cursor == "" || cursor == args["cursor"] {
		return false, fmt.Errorf("Linear MCP pagination did not advance")
	}
	args["cursor"] = cursor
	return true, nil
}

func firstValue(values ...string) string {
	for _, value := range values {
		if value != "" {
			return value
		}
	}
	return ""
}

func (m *linearMCP) teamStatuses(team string) (map[string]mcpEntity, error) {
	if result := m.statuses[team]; result != nil {
		return result, nil
	}
	var raw json.RawMessage
	if err := m.call("list_issue_statuses", map[string]any{"team": team}, &raw); err != nil {
		return nil, err
	}
	var states []mcpEntity
	if err := json.Unmarshal(raw, &states); err != nil {
		var page struct{ Statuses, Nodes []mcpEntity }
		if err := json.Unmarshal(raw, &page); err != nil {
			return nil, err
		}
		states = append(page.Statuses, page.Nodes...)
	}
	result := make(map[string]mcpEntity)
	for _, state := range states {
		if entityID.MatchString(state.ID) {
			result[state.ID] = state
		}
	}
	m.statuses[team] = result
	return result, nil
}

func (m *linearMCP) readIssue(id string) (mcpIssue, error) {
	var raw mcpIssue
	err := m.call("get_issue", map[string]any{"id": id, "includeRelations": true}, &raw)
	if err == nil && (raw.ID != id || raw.Identifier == "") {
		err = fmt.Errorf("Linear MCP did not confirm issue %s", id)
	}
	return raw, err
}

func (m *linearMCP) issue(ctx context.Context, id string) (Issue, error) {
	raw, err := m.readIssue(id)
	if err != nil {
		return Issue{}, err
	}
	issue := Issue{
		ID: raw.ID, Identifier: raw.Identifier, Title: raw.Title, Description: raw.Description,
		URL: raw.URL, ArchivedAt: raw.ArchivedAt,
		Team:     entity{ID: firstValue(raw.TeamID, raw.Team.ID)},
		Project:  entity{ID: firstValue(raw.ProjectID, raw.Project.ID)},
		State:    entity{ID: firstValue(raw.StateID, raw.StatusID, raw.State.ID, raw.Status.ID)},
		LabelIDs: slices.Clone(raw.LabelIDs),
	}
	if issue.Team.ID == "" && raw.Team.Name != "" {
		var team mcpEntity
		if err := m.call("get_team", map[string]any{"query": raw.Team.Name}, &team); err != nil {
			return issue, err
		}
		issue.Team.ID = team.ID
	}
	if issue.Project.ID == "" && raw.Project.Name != "" {
		projects, err := m.projects(ctx)
		if err != nil {
			return issue, err
		}
		issue.Project.ID, err = findSelector("project", raw.Project.Name, projects)
		if err != nil {
			return issue, err
		}
		if issue.Project.ID == "" {
			return issue, fmt.Errorf("Linear MCP could not resolve the project for %s", raw.Identifier)
		}
	}
	if issue.State.ID == "" && issue.Team.ID != "" {
		states, err := m.teamStatuses(issue.Team.ID)
		if err != nil {
			return issue, err
		}
		for _, state := range states {
			if state.Name == firstValue(raw.State.Name, raw.Status.Name) {
				if issue.State.ID != "" {
					return issue, fmt.Errorf("ambiguous Linear status name for %s", raw.Identifier)
				}
				issue.State.ID = state.ID
			}
		}
	}
	if issue.Team.ID == "" || issue.State.ID == "" {
		return issue, fmt.Errorf("Linear MCP could not resolve the issue team or status by UUID")
	}
	for _, label := range raw.Labels {
		if label.ID != "" {
			issue.LabelIDs = append(issue.LabelIDs, label.ID)
			continue
		}
		if len(m.route.Labels) == 0 {
			continue
		}
		id, err := m.labelID(issue.Team.ID, label.Name)
		if err != nil {
			return issue, err
		}
		issue.LabelIDs = append(issue.LabelIDs, id)
	}
	parent := raw.Parent
	if parent == nil && raw.ParentID != "" {
		parentIssue, err := m.readIssue(raw.ParentID)
		if err != nil {
			return issue, err
		}
		parent = &parentIssue
	}
	if parent != nil {
		issue.Parent.ID, issue.Parent.Title, issue.Parent.Description, issue.Parent.URL = parent.ID, parent.Title, parent.Description, parent.URL
	}
	var blockers []Dependency
	for _, blockedBy := range raw.Relations.BlockedBy {
		var d Dependency
		d.ID = firstValue(blockedBy.ID, blockedBy.Identifier)
		d.Type = "blocks"
		d.Issue.Identifier, d.Issue.Title, d.Issue.URL = blockedBy.Identifier, blockedBy.Title, blockedBy.URL
		d.Issue.State.Type = firstValue(blockedBy.State.Type, blockedBy.Status.Type)
		blockers = append(blockers, d)
	}
	m.relations[id] = blockers
	return issue, nil
}

func (m *linearMCP) labelID(team, name string) (string, error) {
	if name == "" {
		return "", fmt.Errorf("Linear MCP returned a label without a name or ID")
	}
	args := map[string]any{"team": team, "limit": 50}
	if _, ok := m.tools["list_issue_labels"]["name"]; ok {
		args["name"] = name
	}
	var id string
	for {
		var page mcpPage
		if err := m.call("list_issue_labels", args, &page); err != nil {
			return "", err
		}
		for _, label := range append(page.Labels, page.Nodes...) {
			if label.Name != name {
				continue
			}
			if id != "" && label.ID != id {
				return "", fmt.Errorf("ambiguous Linear label %q; cannot confirm eligibility by UUID", name)
			}
			id = label.ID
		}
		more, err := mcpNext(page, args)
		if err != nil {
			return "", err
		}
		if !more {
			break
		}
	}
	if !entityID.MatchString(id) {
		return "", fmt.Errorf("Linear MCP could not resolve label %q by UUID", name)
	}
	return id, nil
}

func (m *linearMCP) dependencies(_ context.Context, id string) ([]Dependency, error) {
	return slices.Clone(m.relations[id]), nil
}

func (m *linearMCP) comments(_ context.Context, id string) ([]Comment, error) {
	var raw json.RawMessage
	if err := m.call("list_comments", map[string]any{"issueId": id}, &raw); err != nil {
		return nil, err
	}
	var comments []Comment
	if err := json.Unmarshal(raw, &comments); err != nil {
		var wrapper struct {
			Comments    []Comment
			HasNextPage bool
		}
		if err := json.Unmarshal(raw, &wrapper); err != nil {
			return nil, err
		}
		if wrapper.HasNextPage {
			return nil, fmt.Errorf("Linear MCP returned a partial comment thread")
		}
		comments = wrapper.Comments
	}
	return comments, nil
}

func (m *linearMCP) move(ctx context.Context, id, status string) error {
	var result json.RawMessage
	if err := m.call("save_issue", map[string]any{"id": id, "state": status}, &result); err != nil {
		return err
	}
	issue, err := m.issue(ctx, id)
	if err == nil && issue.State.ID != status {
		return fmt.Errorf("Linear MCP did not confirm the status update")
	}
	return err
}

func (m *linearMCP) commentTool() string {
	for _, name := range []string{"save_comment", "create_comment"} {
		if _, ok := m.tools[name]; ok {
			return name
		}
	}
	return ""
}

func (m *linearMCP) comment(ctx context.Context, issue, id, body string) error {
	var result json.RawMessage
	body += "\n\n" + mcpCommentMarker(id)
	return m.call(m.commentTool(), map[string]any{"issueId": issue, "body": body}, &result)
}

func mcpCommentMarker(id string) string {
	return "<!-- dstack-linear:" + id + " -->"
}

func matchesComment(comment Comment, id string) bool {
	return comment.ID == id || strings.HasSuffix(strings.TrimSpace(comment.Body), mcpCommentMarker(id))
}
