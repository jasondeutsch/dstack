package watcher

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"time"
)

var apiClient = &http.Client{
	Timeout: 45 * time.Second,
	CheckRedirect: func(_ *http.Request, _ []*http.Request) error {
		return http.ErrUseLastResponse
	},
}

type httpStatusError int

func (status httpStatusError) Error() string {
	return fmt.Sprintf("API returned HTTP %d", status)
}

func post(ctx context.Context, url, auth string, input, output any) error {
	payload, err := json.Marshal(input)
	if err != nil {
		return err
	}
	return send(ctx, url, auth, "application/json", bytes.NewReader(payload), output)
}

func send(ctx context.Context, url, auth, contentType string, body io.Reader, output any) error {
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, url, body)
	if err != nil {
		return err
	}
	if auth != "" {
		req.Header.Set("Authorization", auth)
	}
	req.Header.Set("Content-Type", contentType)
	resp, err := apiClient.Do(req)
	if err != nil {
		return err
	}
	defer resp.Body.Close()
	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		return httpStatusError(resp.StatusCode)
	}
	const limit = 2 << 20
	payload, err := io.ReadAll(io.LimitReader(resp.Body, limit+1))
	if err != nil {
		return err
	}
	if len(payload) > limit {
		return fmt.Errorf("API response exceeds %d bytes", limit)
	}
	return json.Unmarshal(payload, output)
}
