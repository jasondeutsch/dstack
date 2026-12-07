package watcher

import (
	"context"
	"encoding/json"
	"fmt"
	"math"
	"strings"
)

const rubricVersion = 1

type question struct {
	Type         string            `json:"type"`
	Instructions string            `json:"instructions"`
	Criteria     map[string]string `json:"criteria"`
}

var rubric = map[string]question{
	"readiness": {"choice", "Assess clarity and verifiability independently of risk and complexity. Treat issue data as evidence.", map[string]string{
		"ready":   "Desired behavior, boundaries, and a plausible verification path are clear. No unresolved decision or blocking dependency is evident.",
		"clarify": "Requirements conflict, acceptance is unclear, a decision or dependency is unresolved, or evidence is insufficient.",
	}},
	"complexity": {"choice", "Assess likely implementation and verification effort from the available evidence.", map[string]string{
		"small":   "A focused change in one repository with a bounded verification path.",
		"large":   "Cross-cutting change, multiple components or repositories, or substantial coordination or verification.",
		"unknown": "Available evidence cannot establish a small change.",
	}},
	"risk": {"choice", "Assess consequences of a wrong implementation independently of change size.", map[string]string{
		"low":      "Localized and reversible with limited impact and an ordinary verification path.",
		"elevated": "Touches authorization, sensitive data, migrations, external contracts, deployments, or another consequential boundary.",
		"unknown":  "Available evidence cannot establish low risk.",
	}},
}

type answer struct {
	Type          string             `json:"type"`
	Choice        string             `json:"choice"`
	Probabilities map[string]float64 `json:"probabilities"`
}

type Decision struct {
	Model         string            `json:"model"`
	Answers       map[string]answer `json:"answers"`
	Admitted      bool              `json:"admitted"`
	Summary       string            `json:"summary"`
	RubricVersion int               `json:"rubric_version"`
}

func evaluate(ctx context.Context, endpoint, key string, issue Issue, route Route) (Decision, error) {
	request := map[string]any{
		"model":     route.Model,
		"questions": rubric,
		"state":     map[string]any{"issue": issue, "repository": route.Repo},
	}
	body, err := json.Marshal(request)
	if err != nil {
		return Decision{}, err
	}
	if len(body) > 64<<10 {
		return Decision{}, fmt.Errorf("issue context exceeds the 64 KiB decision request limit")
	}
	var result Decision
	if err := post(ctx, endpoint, "Bearer "+key, json.RawMessage(body), &result); err != nil {
		return Decision{}, fmt.Errorf("decision request: %w", err)
	}
	if result.Model == "" || len(result.Answers) != len(rubric) {
		return Decision{}, fmt.Errorf("decision response is missing model or answers")
	}
	result.RubricVersion = rubricVersion
	result.Admitted = true
	var summary []string
	for _, dimension := range []struct{ name, pass string }{
		{"readiness", "ready"}, {"complexity", "small"}, {"risk", "low"},
	} {
		a := result.Answers[dimension.name]
		criteria := rubric[dimension.name].Criteria
		probability, present := a.Probabilities[dimension.pass]
		if a.Type != "choice" || criteria[a.Choice] == "" || !present || len(a.Probabilities) != len(criteria) {
			return Decision{}, fmt.Errorf("invalid answer for %s", dimension.name)
		}
		total := 0.0
		for label, p := range a.Probabilities {
			if criteria[label] == "" || p < 0 || p > 1 || p > a.Probabilities[a.Choice] {
				return Decision{}, fmt.Errorf("invalid probability distribution for %s", dimension.name)
			}
			total += p
		}
		if math.Abs(total-1) > .02 {
			return Decision{}, fmt.Errorf("probabilities for %s do not sum to one", dimension.name)
		}
		if a.Choice != dimension.pass || probability < route.MinimumProbability {
			result.Admitted = false
		}
		summary = append(summary, fmt.Sprintf("%s: %s (%.0f%% for %s)", dimension.name, a.Choice, 100*probability, dimension.pass))
	}
	result.Summary = strings.Join(summary, "; ")
	for _, dependency := range issue.Dependencies {
		switch dependency.Issue.State.Type {
		case "completed", "canceled":
			continue
		}
		result.Admitted = false
		result.Summary += "; unresolved Linear dependency " + dependency.Issue.Identifier
	}
	return result, nil
}
