package watcher

import (
	"context"
	"fmt"
	"slices"
	"strings"
	"unicode"
)

type namedEntity struct {
	ID, Name string
}

type linearCatalog interface {
	projects(context.Context) ([]namedEntity, error)
	teams(context.Context) ([]namedEntity, error)
	statusesForTeam(context.Context, string) ([]namedEntity, error)
}

func resolveRoute(ctx context.Context, catalog linearCatalog, route Route) (Route, error) {
	projects, err := resolveSelectors(ctx, "project", route.Projects, catalog.projects)
	if err != nil {
		return route, err
	}
	loadTeams := func() ([]namedEntity, error) { return catalog.teams(ctx) }
	teamDirectory := cachedCatalog(loadTeams)
	teams, err := resolveSelectors(ctx, "team", route.Teams, func(context.Context) ([]namedEntity, error) {
		return teamDirectory()
	})
	if err != nil {
		return route, err
	}

	statusesByTeam := make(map[string][]namedEntity)
	loadStatuses := func(team string) ([]namedEntity, error) {
		if cached, ok := statusesByTeam[team]; ok {
			return cached, nil
		}
		states, err := catalog.statusesForTeam(ctx, team)
		if err == nil {
			statusesByTeam[team] = states
		}
		return states, err
	}
	eligibleTeams := teams
	var statuses []string
	for _, selector := range route.Statuses {
		selector = strings.TrimSpace(selector)
		if entityID.MatchString(selector) {
			statuses = appendUnique(statuses, strings.ToLower(selector))
			continue
		}
		if len(eligibleTeams) == 0 {
			visible, err := teamDirectory()
			if err != nil {
				return route, err
			}
			for _, team := range visible {
				if entityID.MatchString(team.ID) {
					eligibleTeams = appendUnique(eligibleTeams, team.ID)
				}
			}
		}
		found := false
		for _, team := range eligibleTeams {
			states, err := loadStatuses(team)
			if err != nil {
				return route, err
			}
			id, err := findSelector("status", selector, states)
			if err != nil {
				return route, fmt.Errorf("team %s: %w", team, err)
			}
			if id != "" {
				statuses = appendUnique(statuses, id)
				found = true
			}
		}
		if !found {
			return route, fmt.Errorf("no status named %q in the selected teams", selector)
		}
	}

	updates := make(map[string]Update, len(route.Updates))
	for event, update := range route.Updates {
		destinations := make(map[string]string, len(update.StatusByTeam))
		for team, status := range update.StatusByTeam {
			resolved, err := resolveSelectors(ctx, "team", []string{team}, func(context.Context) ([]namedEntity, error) {
				return teamDirectory()
			})
			if err != nil {
				return route, fmt.Errorf("%s: %w", event, err)
			}
			teamID := resolved[0]
			status = strings.TrimSpace(status)
			if entityID.MatchString(status) {
				status = strings.ToLower(status)
			} else {
				states, err := loadStatuses(teamID)
				if err != nil {
					return route, err
				}
				id, err := findSelector("status", status, states)
				if err != nil {
					return route, fmt.Errorf("%s for team %q: %w", event, team, err)
				}
				if id == "" {
					return route, fmt.Errorf("%s: no status named %q for team %q", event, status, team)
				}
				status = id
			}
			if existing := destinations[teamID]; existing != "" && existing != status {
				return route, fmt.Errorf("%s: multiple destination statuses for team %q", event, team)
			}
			destinations[teamID] = status
		}
		update.StatusByTeam = destinations
		updates[event] = update
	}

	route.Projects, route.Teams, route.Statuses, route.Updates = projects, teams, statuses, updates
	return route, nil
}

func cachedCatalog(load func() ([]namedEntity, error)) func() ([]namedEntity, error) {
	var loaded bool
	var entities []namedEntity
	var err error
	return func() ([]namedEntity, error) {
		if !loaded {
			entities, err = load()
			loaded = true
		}
		return entities, err
	}
}

func resolveSelectors(ctx context.Context, kind string, selectors []string, load func(context.Context) ([]namedEntity, error)) ([]string, error) {
	get := cachedCatalog(func() ([]namedEntity, error) { return load(ctx) })
	var ids []string
	for _, selector := range selectors {
		selector = strings.TrimSpace(selector)
		if entityID.MatchString(selector) {
			ids = appendUnique(ids, strings.ToLower(selector))
			continue
		}
		entities, err := get()
		if err != nil {
			return nil, err
		}
		id, err := findSelector(kind, selector, entities)
		if err != nil {
			return nil, err
		}
		if id == "" {
			return nil, fmt.Errorf("no Linear %s named %q", kind, selector)
		}
		ids = appendUnique(ids, id)
	}
	return ids, nil
}

func findSelector(kind, selector string, entries []namedEntity) (string, error) {
	var exact, equivalent []string
	for _, entry := range entries {
		if !entityID.MatchString(entry.ID) || entry.Name == "" {
			continue
		}
		if strings.EqualFold(selector, strings.TrimSpace(entry.Name)) {
			exact = appendUnique(exact, entry.ID)
		} else if kind == "status" && statusName(entry.Name) == statusName(selector) {
			equivalent = appendUnique(equivalent, entry.ID)
		}
	}
	if len(exact) == 0 {
		exact = equivalent
	}
	switch len(exact) {
	case 0:
		return "", nil
	case 1:
		return exact[0], nil
	default:
		return "", fmt.Errorf("ambiguous Linear %s name %q; use its UUID", kind, selector)
	}
}

func appendUnique(values []string, value string) []string {
	if slices.Contains(values, value) {
		return values
	}
	return append(values, value)
}

func statusName(name string) string {
	return strings.Map(func(r rune) rune {
		if unicode.IsSpace(r) || r == '-' || r == '_' {
			return -1
		}
		return unicode.ToLower(r)
	}, name)
}
