package watcher

import (
	"context"
	"fmt"
)

func (l *linearClient) projects(ctx context.Context) ([]namedEntity, error) {
	return l.catalog(ctx, "projects")
}

func (l *linearClient) teams(ctx context.Context) ([]namedEntity, error) {
	return l.catalog(ctx, "teams")
}

func (l *linearClient) catalog(ctx context.Context, field string) ([]namedEntity, error) {
	return readCatalog(func(cursor *string) (connection[namedEntity], error) {
		var data map[string]connection[namedEntity]
		query := `query WatcherCatalog($after: String) { ` + field +
			`(first: 100, after: $after) { nodes { id name } ` + pageInfo + ` } }`
		err := l.query(ctx, query, map[string]any{"after": cursor}, &data)
		page, ok := data[field]
		if err == nil && !ok {
			err = fmt.Errorf("Linear returned no %s catalog", field)
		}
		return page, err
	})
}

func (l *linearClient) statusesForTeam(ctx context.Context, team string) ([]namedEntity, error) {
	return readCatalog(func(cursor *string) (connection[namedEntity], error) {
		var data struct {
			Team *struct{ States connection[namedEntity] }
		}
		err := l.query(ctx, `query WatcherTeamStatuses($team: String!, $after: String) {
			team(id: $team) { states(first: 100, after: $after) { nodes { id name } `+pageInfo+` } } }`,
			map[string]any{"team": team, "after": cursor}, &data)
		if err != nil {
			return connection[namedEntity]{}, err
		}
		if data.Team == nil {
			return connection[namedEntity]{}, fmt.Errorf("Linear team %s is unavailable", team)
		}
		return data.Team.States, nil
	})
}

func readCatalog(load func(*string) (connection[namedEntity], error)) ([]namedEntity, error) {
	var entries []namedEntity
	var cursor *string
	for {
		page, err := load(cursor)
		if err != nil {
			return nil, err
		}
		entries = append(entries, page.Nodes...)
		cursor, err = nextPage(page, cursor)
		if err != nil || cursor == nil {
			return entries, err
		}
	}
}

func (m *linearMCP) projects(_ context.Context) ([]namedEntity, error) {
	return m.catalog("list_projects", "projects")
}

func (m *linearMCP) teams(_ context.Context) ([]namedEntity, error) {
	return m.catalog("list_teams", "teams")
}

func (m *linearMCP) catalog(tool, field string) ([]namedEntity, error) {
	args := map[string]any{}
	if _, ok := m.tools[tool]["limit"]; ok {
		args["limit"] = 100
	}
	var entries []namedEntity
	for {
		var page struct {
			Projects, Teams    *[]namedEntity
			HasNextPage        bool
			Cursor, NextCursor string
		}
		if err := m.call(tool, args, &page); err != nil {
			return nil, err
		}
		nodes := page.Projects
		if field == "teams" {
			nodes = page.Teams
		}
		if nodes == nil {
			return nil, fmt.Errorf("Linear MCP returned no %s catalog", field)
		}
		entries = append(entries, *nodes...)
		more, err := mcpNext(mcpPage{
			HasNextPage: page.HasNextPage, Cursor: page.Cursor, NextCursor: page.NextCursor,
		}, args)
		if err != nil || !more {
			return entries, err
		}
	}
}

func (m *linearMCP) statusesForTeam(_ context.Context, team string) ([]namedEntity, error) {
	states, err := m.teamStatuses(team)
	if err != nil {
		return nil, err
	}
	result := make([]namedEntity, 0, len(states))
	for id, status := range states {
		result = append(result, namedEntity{ID: id, Name: status.Name})
	}
	return result, nil
}
