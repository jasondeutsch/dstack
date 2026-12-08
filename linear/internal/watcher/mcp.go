package watcher

import (
	"bufio"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"
	"syscall"
	"time"
)

const mcpBridge = "mcp-remote@0.18.0"
const linearMCPURL = "https://mcp.linear.app/mcp"

// Login uses the same local credential directory as watch and resume.
func Login(ctx context.Context, configPath string, log io.Writer) error {
	dir, err := filepath.Abs(filepath.Dir(configPath))
	if err != nil {
		return err
	}
	cfg := Config{MCPDir: filepath.Join(dir, ".mcp-auth")}
	if _, err := os.Stat(configPath); err == nil {
		cfg, err = LoadConfig(configPath)
		if err != nil {
			return fmt.Errorf("load config: %w", err)
		}
	} else if !errors.Is(err, os.ErrNotExist) {
		return err
	}
	ctx, cancel := context.WithTimeout(ctx, 5*time.Minute)
	defer cancel()
	mcp, err := startMCP(ctx, cfg, "", log)
	if err != nil {
		return err
	}
	defer mcp.close()
	if _, ok := mcp.tools["list_issues"]; !ok {
		return fmt.Errorf("Linear MCP connected but does not expose the issue-list tool")
	}
	fmt.Fprintf(log, "Linear MCP connected. Local credentials are managed in %s\n", filepath.Join(dir, ".mcp-auth"))
	return nil
}

type mcpClient struct {
	cmd    *exec.Cmd
	writer *json.Encoder
	reader *bufio.Scanner
	cancel context.CancelFunc
	nextID int
	tools  map[string]map[string]json.RawMessage
}

func startMCP(ctx context.Context, cfg Config, activeDecisionKey string, log io.Writer) (*mcpClient, error) {
	if err := os.MkdirAll(cfg.MCPDir, 0700); err != nil {
		return nil, err
	}
	dir, err := os.Lstat(cfg.MCPDir)
	if err != nil {
		return nil, err
	}
	if !dir.IsDir() || dir.Mode().Perm()&0077 != 0 {
		return nil, fmt.Errorf("Linear MCP credential directory must be private: %s", cfg.MCPDir)
	}
	ctx, cancel := context.WithCancel(ctx)
	cmd := exec.CommandContext(ctx, "npx", "-y", mcpBridge, linearMCPURL, "--transport", "http-only")
	cmd.SysProcAttr = &syscall.SysProcAttr{Setpgid: true}
	cmd.Cancel = func() error {
		err := syscall.Kill(-cmd.Process.Pid, syscall.SIGKILL)
		if errors.Is(err, syscall.ESRCH) {
			return os.ErrProcessDone
		}
		return err
	}
	cmd.WaitDelay = 5 * time.Second
	for _, variable := range os.Environ() {
		key, _, _ := strings.Cut(variable, "=")
		if key != activeDecisionKey && !cfg.isDecisionKey(key) &&
			!slices.Contains([]string{"MCP_REMOTE_CONFIG_DIR", linearKey, linearClientID, linearClientSecret}, key) {
			cmd.Env = append(cmd.Env, variable)
		}
	}
	cmd.Env = append(cmd.Env, "MCP_REMOTE_CONFIG_DIR="+cfg.MCPDir)
	// The bridge opens the browser. Its diagnostic output can contain consent
	// links and OAuth state, so keep it out of captured CLI logs.
	cmd.Stderr = io.Discard
	input, err := cmd.StdinPipe()
	if err != nil {
		cancel()
		return nil, err
	}
	output, err := cmd.StdoutPipe()
	if err != nil {
		cancel()
		return nil, err
	}
	if err := cmd.Start(); err != nil {
		cancel()
		return nil, err
	}
	reader := bufio.NewScanner(output)
	reader.Buffer(make([]byte, 64<<10), 8<<20)
	client := &mcpClient{cmd: cmd, writer: json.NewEncoder(input), reader: reader, cancel: cancel}
	fmt.Fprintln(log, "Connecting to Linear MCP. Approve the browser prompt if it opens.")
	err = client.initialize()
	if err != nil {
		client.close()
		return nil, err
	}
	return client, nil
}

func (m *mcpClient) close() {
	m.cancel()
	_ = m.cmd.Wait()
}

func (m *mcpClient) request(method string, params any, out any) error {
	m.nextID++
	if err := m.writer.Encode(map[string]any{"jsonrpc": "2.0", "id": m.nextID, "method": method, "params": params}); err != nil {
		return fmt.Errorf("send Linear MCP %s: %w", method, err)
	}
	for m.reader.Scan() {
		var reply struct {
			ID     int             `json:"id"`
			Result json.RawMessage `json:"result"`
			Error  *struct {
				Code int `json:"code"`
			} `json:"error"`
		}
		if json.Unmarshal(m.reader.Bytes(), &reply) != nil || reply.ID != m.nextID {
			continue
		}
		if reply.Error != nil {
			return fmt.Errorf("Linear MCP %s failed with JSON-RPC code %d", method, reply.Error.Code)
		}
		return json.Unmarshal(reply.Result, out)
	}
	if err := m.reader.Err(); err != nil {
		return fmt.Errorf("read Linear MCP %s: %w", method, err)
	}
	return fmt.Errorf("Linear MCP closed during %s; check that browser authorization completed and Node.js can run %s", method, mcpBridge)
}

func (m *mcpClient) initialize() error {
	var init struct {
		ProtocolVersion string `json:"protocolVersion"`
	}
	if err := m.request("initialize", map[string]any{
		"protocolVersion": "2025-06-18", "capabilities": map[string]any{},
		"clientInfo": map[string]string{"name": "dstack-linear", "version": "0.1.0"},
	}, &init); err != nil {
		return err
	}
	if init.ProtocolVersion == "" {
		return fmt.Errorf("Linear MCP returned no protocol version")
	}
	if err := m.writer.Encode(map[string]string{"jsonrpc": "2.0", "method": "notifications/initialized"}); err != nil {
		return err
	}
	m.tools = make(map[string]map[string]json.RawMessage)
	params := map[string]string{}
	for {
		var page struct {
			Tools []struct {
				Name        string
				InputSchema struct {
					Properties map[string]json.RawMessage
				}
			}
			NextCursor string `json:"nextCursor"`
		}
		if err := m.request("tools/list", params, &page); err != nil {
			return err
		}
		for _, tool := range page.Tools {
			m.tools[tool.Name] = tool.InputSchema.Properties
		}
		if page.NextCursor == "" {
			return nil
		}
		if page.NextCursor == params["cursor"] {
			return fmt.Errorf("Linear MCP tool pagination did not advance")
		}
		params["cursor"] = page.NextCursor
	}
}

func (m *mcpClient) call(tool string, arguments map[string]any, out any) error {
	properties, ok := m.tools[tool]
	if !ok {
		return fmt.Errorf("Linear MCP tool %q is unavailable for the authorized connection", tool)
	}
	for key := range arguments {
		if _, ok := properties[key]; !ok {
			return fmt.Errorf("Linear MCP tool %q no longer advertises %q", tool, key)
		}
	}
	var result struct {
		Structured json.RawMessage `json:"structuredContent"`
		Content    []struct{ Type, Text string }
		IsError    bool `json:"isError"`
	}
	if err := m.request("tools/call", map[string]any{"name": tool, "arguments": arguments}, &result); err != nil {
		return err
	}
	if result.IsError {
		return fmt.Errorf("Linear MCP tool %q could not complete the request", tool)
	}
	for _, content := range result.Content {
		if content.Type == "text" && json.Valid([]byte(content.Text)) {
			return json.Unmarshal([]byte(content.Text), out)
		}
	}
	if len(result.Structured) != 0 && string(result.Structured) != "null" {
		return json.Unmarshal(result.Structured, out)
	}
	return fmt.Errorf("Linear MCP tool %q returned no JSON data", tool)
}
