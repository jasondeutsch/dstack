package watcher

import (
	"context"
	"crypto/sha256"
	"errors"
	"fmt"
	"net/http"
	"slices"
)

type entity struct {
	ID string
}

type Comment struct {
	ID   string `json:"id"`
	Body string `json:"body"`
}

type Dependency struct {
	ID    string `json:"id"`
	Type  string `json:"type"`
	Issue struct {
		Identifier string `json:"identifier"`
		Title      string `json:"title"`
		URL        string `json:"url"`
		State      struct {
			Type string `json:"type"`
		} `json:"state"`
	} `json:"issue"`
}

type Issue struct {
	ID          string   `json:"id"`
	Identifier  string   `json:"identifier"`
	Title       string   `json:"title"`
	Description string   `json:"description"`
	URL         string   `json:"url"`
	ArchivedAt  *string  `json:"archivedAt"`
	Team        entity   `json:"team"`
	Project     entity   `json:"project"`
	State       entity   `json:"state"`
	LabelIDs    []string `json:"labelIds"`
	Parent      struct {
		ID          string `json:"id"`
		Title       string `json:"title"`
		Description string `json:"description"`
		URL         string `json:"url"`
	} `json:"parent"`
	Comments     []Comment    `json:"comments"`
	Dependencies []Dependency `json:"dependencies"`
}

type connection[T any] struct {
	Nodes    []T `json:"nodes"`
	PageInfo struct {
		EndCursor   string `json:"endCursor"`
		HasNextPage bool   `json:"hasNextPage"`
	} `json:"pageInfo"`
}

const pageInfo = "pageInfo { endCursor hasNextPage }"
const issueFields = `id identifier title description url archivedAt team { id } project { id } state { id } labelIds
	parent { id title description url }`

type linearClient struct {
	endpoint string
	key      string
	oauth    *linearOAuth
}

func (l *linearClient) query(ctx context.Context, query string, variables map[string]any, data any) error {
	auth, err := l.authorization(ctx, "")
	if err != nil {
		return err
	}
	envelope := struct {
		Data   any
		Errors []struct{ Message string }
	}{Data: data}
	input := map[string]any{"query": query, "variables": variables}
	err = post(ctx, l.endpoint, auth, input, &envelope)
	if l.oauth != nil && errors.Is(err, httpStatusError(http.StatusUnauthorized)) {
		auth, err = l.authorization(ctx, auth)
		if err != nil {
			return err
		}
		err = post(ctx, l.endpoint, auth, input, &envelope)
	}
	if err != nil {
		return fmt.Errorf("Linear: %w", err)
	}
	if len(envelope.Errors) != 0 {
		return fmt.Errorf("Linear: %s", envelope.Errors[0].Message)
	}
	if envelope.Data == nil {
		return fmt.Errorf("Linear returned no data")
	}
	return nil
}

func (l *linearClient) validateUpdates(ctx context.Context, route Route) error {
	if l.oauth != nil {
		if err := l.oauth.validateUpdates(route); err != nil {
			return err
		}
	}
	statusTeams := make(map[string]string)
	for _, update := range route.Updates {
		for team, status := range update.StatusByTeam {
			owner, ok := statusTeams[status]
			if !ok {
				var result struct {
					WorkflowState struct {
						Team       entity
						ArchivedAt *string
					}
				}
				err := l.query(ctx, `query WatcherStatus($id: String!) { workflowState(id: $id) { team { id } archivedAt } }`,
					map[string]any{"id": status}, &result)
				if err != nil {
					return err
				}
				owner = result.WorkflowState.Team.ID
				if result.WorkflowState.ArchivedAt != nil {
					return fmt.Errorf("Linear status %s is archived", status)
				}
				statusTeams[status] = owner
			}
			if owner != team {
				return fmt.Errorf("Linear status %s does not belong to team %s", status, team)
			}
		}
	}
	return nil
}

func (l *linearClient) candidates(ctx context.Context, route Route, visit func(string) (bool, error)) error {
	filter := map[string]any{
		"project": map[string]any{"id": map[string]any{"in": route.Projects}},
		"state":   map[string]any{"id": map[string]any{"in": route.Statuses}},
	}
	if len(route.Labels) > 0 {
		filter["labels"] = map[string]any{"id": map[string]any{"in": route.Labels}}
	}
	if len(route.Teams) > 0 {
		filter["team"] = map[string]any{"id": map[string]any{"in": route.Teams}}
	}
	var cursor *string
	for {
		var data struct{ Issues connection[entity] }
		err := l.query(ctx, `query WatcherCandidates($filter: IssueFilter!, $after: String) {
			issues(filter: $filter, first: 50, after: $after, orderBy: createdAt) { nodes { id } `+pageInfo+` } }`,
			map[string]any{"filter": filter, "after": cursor}, &data)
		if err != nil {
			return err
		}
		for _, candidate := range data.Issues.Nodes {
			if !entityID.MatchString(candidate.ID) {
				return fmt.Errorf("Linear returned an invalid candidate ID")
			}
			stop, err := visit(candidate.ID)
			if err != nil || stop {
				return err
			}
		}
		cursor, err = nextPage(data.Issues, cursor)
		if err != nil || cursor == nil {
			return err
		}
	}
}

func nextPage[T any](page connection[T], prior *string) (*string, error) {
	if !page.PageInfo.HasNextPage {
		return nil, nil
	}
	cursor := page.PageInfo.EndCursor
	if cursor == "" || prior != nil && cursor == *prior {
		return nil, fmt.Errorf("Linear pagination did not advance")
	}
	return &cursor, nil
}

func (l *linearClient) issue(ctx context.Context, id string) (Issue, error) {
	var data struct{ Issue Issue }
	err := l.query(ctx, `query WatcherIssue($id: String!) {
		issue(id: $id) { `+issueFields+` } }`, map[string]any{"id": id}, &data)
	if err != nil {
		return data.Issue, err
	}
	if data.Issue.ID != id || data.Issue.State.ID == "" || data.Issue.Team.ID == "" || data.Issue.Identifier == "" {
		return data.Issue, fmt.Errorf("Linear issue %s is missing identity or state", id)
	}
	return data.Issue, nil
}

func (l *linearClient) comments(ctx context.Context, id string) ([]Comment, error) {
	var comments []Comment
	var cursor *string
	for {
		var data struct {
			Issue struct{ Comments connection[Comment] }
		}
		err := l.query(ctx, `query WatcherComments($id: String!, $after: String) {
			issue(id: $id) { comments(first: 50, after: $after) { nodes { id body } `+pageInfo+` } } }`,
			map[string]any{"id": id, "after": cursor}, &data)
		if err != nil {
			return nil, err
		}
		comments = append(comments, data.Issue.Comments.Nodes...)
		cursor, err = nextPage(data.Issue.Comments, cursor)
		if err != nil || cursor == nil {
			return comments, err
		}
	}
}

func (l *linearClient) dependencies(ctx context.Context, id string) ([]Dependency, error) {
	var blockers []Dependency
	var cursor *string
	for {
		var data struct {
			Issue struct{ InverseRelations connection[Dependency] }
		}
		err := l.query(ctx, `query WatcherDependencies($id: String!, $after: String) {
			issue(id: $id) { inverseRelations(first: 50, after: $after) {
				nodes { id type issue { identifier title url state { type } } } `+pageInfo+` } } }`,
			map[string]any{"id": id, "after": cursor}, &data)
		if err != nil {
			return nil, err
		}
		page := data.Issue.InverseRelations
		for _, relation := range page.Nodes {
			if relation.Type == "blocks" {
				blockers = append(blockers, relation)
			}
		}
		cursor, err = nextPage(page, cursor)
		if err != nil || cursor == nil {
			return blockers, err
		}
	}
}

func (l *linearClient) move(ctx context.Context, issue, status string) error {
	var data struct {
		IssueUpdate struct {
			Success bool
			Issue   struct{ State entity }
		}
	}
	err := l.query(ctx, `mutation WatcherMove($id: String!, $status: String!) {
		issueUpdate(id: $id, input: {stateId: $status}) { success issue { state { id } } } }`,
		map[string]any{"id": issue, "status": status}, &data)
	if err == nil && (!data.IssueUpdate.Success || data.IssueUpdate.Issue.State.ID != status) {
		return fmt.Errorf("Linear did not confirm the status update")
	}
	return err
}

func (l *linearClient) comment(ctx context.Context, issue, id, body string) error {
	var data struct {
		CommentCreate struct {
			Success bool
			Comment entity
		}
	}
	err := l.query(ctx, `mutation WatcherComment($issue: String!, $id: String!, $body: String!) {
		commentCreate(input: {issueId: $issue, id: $id, body: $body, doNotSubscribeToIssue: true}) { success comment { id } } }`,
		map[string]any{"issue": issue, "id": id, "body": body}, &data)
	if err == nil && (!data.CommentCreate.Success || data.CommentCreate.Comment.ID != id) {
		return fmt.Errorf("Linear did not confirm the comment")
	}
	return err
}

func (i Issue) matches(route Route, status string) bool {
	if i.ArchivedAt != nil || !slices.Contains(route.Projects, i.Project.ID) || i.State.ID != status {
		return false
	}
	if len(route.Teams) > 0 && !slices.Contains(route.Teams, i.Team.ID) {
		return false
	}
	if len(route.Labels) == 0 {
		return true
	}
	return slices.ContainsFunc(i.LabelIDs, func(label string) bool {
		return slices.Contains(route.Labels, label)
	})
}

func commentID(issue, outcome string) string {
	digest := sha256.Sum256([]byte("dstack-linear:" + issue + ":" + outcome))
	// Linear accepts client-supplied UUIDs in v4 format.
	digest[6] = digest[6]&0x0f | 0x40
	digest[8] = digest[8]&0x3f | 0x80
	return fmt.Sprintf("%x-%x-%x-%x-%x", digest[:4], digest[4:6], digest[6:8], digest[8:10], digest[10:16])
}

func sourceComments(id string, comments []Comment) []Comment {
	return slices.DeleteFunc(comments, func(c Comment) bool {
		return matchesComment(c, commentID(id, "started"))
	})
}
