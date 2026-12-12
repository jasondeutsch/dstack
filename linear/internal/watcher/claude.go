package watcher

import (
	"bufio"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"path/filepath"
	"strings"
)

const claudeResultSchema = `{"type":"object","properties":{"status":{"enum":["ready","blocked"]},"summary":{"type":"string"},"verification":{"type":"array","items":{"type":"string"}}},"required":["status","summary","verification"],"additionalProperties":false}`

func (d delivery) claude(ctx context.Context, role, prompt string) (operatorResult, error) {
	tools := "Read,Grep,Glob,Write,Edit,Bash"
	if role == "review" {
		tools = "Read,Grep,Glob"
	}
	cmd := d.command(ctx, d.run.Worktree, "node", filepath.Join(d.cfg.Dstack, "claude/launch.ts"),
		"--print", "--verbose", "--no-session-persistence", "--output-format", "stream-json", "--json-schema", claudeResultSchema,
		"--tools", tools, "--allowedTools", tools, "--disallowedTools", "mcp__*",
		"--strict-mcp-config", "--mcp-config", `{"mcpServers":{}}`,
		"--permission-mode", "dontAsk")
	cmd.Stdin = strings.NewReader(prompt)
	cmd.Env = append(cmd.Env, "DSTACK_CLAUDE_ROLE="+role, "DSTACK_CLAUDE_INHERIT_LOCK=1")
	pipe, err := cmd.StdoutPipe()
	if err != nil {
		return operatorResult{}, err
	}
	cmd.Stderr = d.log
	if err := cmd.Start(); err != nil {
		return operatorResult{}, err
	}
	scanner := bufio.NewScanner(pipe)
	scanner.Buffer(make([]byte, 64<<10), 8<<20)
	var result operatorResult
	var completed bool
	for scanner.Scan() {
		var event struct {
			Type              string            `json:"type"`
			Subtype           string            `json:"subtype"`
			IsError           bool              `json:"is_error"`
			StructuredOutput  json.RawMessage   `json:"structured_output"`
			PermissionDenials []json.RawMessage `json:"permission_denials"`
			Message           struct {
				Content []struct {
					Type string `json:"type"`
					Text string `json:"text"`
					Name string `json:"name"`
				} `json:"content"`
			} `json:"message"`
		}
		if json.Unmarshal(scanner.Bytes(), &event) != nil {
			continue
		}
		switch event.Type {
		case "assistant":
			for _, part := range event.Message.Content {
				switch part.Type {
				case "tool_use":
					fmt.Fprintf(d.log, "%s · %s tool · %s\n", d.run.Issue.Identifier, role, part.Name)
				case "text":
					for _, line := range strings.Split(part.Text, "\n") {
						switch strings.TrimSpace(line) {
						case "DSTACK_STAGE spec", "DSTACK_STAGE plan", "DSTACK_STAGE build", "DSTACK_STAGE verify":
							fmt.Fprintf(d.log, "%s · %s\n", d.run.Issue.Identifier, strings.TrimPrefix(strings.TrimSpace(line), "DSTACK_STAGE "))
						}
					}
				}
			}
		case "result":
			result = operatorResult{}
			completed = event.Subtype == "success" && !event.IsError && len(event.PermissionDenials) == 0 &&
				len(event.StructuredOutput) > 0 && json.Unmarshal(event.StructuredOutput, &result) == nil
		}
	}
	scanErr := scanner.Err()
	if scanErr != nil {
		_ = cmd.Cancel()
	}
	waitErr := cmd.Wait()
	if err := errors.Join(scanErr, waitErr); err != nil {
		return operatorResult{}, fmt.Errorf("Claude %s: %w", role, err)
	}
	if !completed {
		return operatorResult{}, fmt.Errorf("Claude %s did not return a successful structured result", role)
	}
	return d.validateAgentResult("Claude", role, result)
}
