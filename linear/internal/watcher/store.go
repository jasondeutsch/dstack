package watcher

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"syscall"

	"github.com/go-redis/redis/v8"
)

type Run struct {
	Issue      Issue
	RouteName  string
	Route      Route
	Worktree   string
	Status     string
	Decision   *Decision
	BaseCommit string
	Candidate  string
	Prepared   *operatorResult
	Review     *operatorResult
	PR         string
	Outcome    string
	Detail     string
	Done       bool
}

type store struct {
	*redis.Client
}

func openStore(address string) store {
	return store{redis.NewClient(&redis.Options{Addr: address, MaxRetries: -1})}
}

func runKey(id string) string {
	return "dstack:linear:run:" + id
}

func runID(mode, issueID string) string {
	if mode == "evaluate" {
		return "eval-" + issueID
	}
	return issueID
}

func (r *Run) id() string {
	return runID(r.Route.Mode, r.Issue.ID)
}

func (s store) claim(ctx context.Context, run *Run) (bool, error) {
	body, err := json.Marshal(run)
	if err != nil {
		return false, err
	}
	return s.SetNX(ctx, runKey(run.id()), body, 0).Result()
}

func (s store) save(ctx context.Context, run *Run) error {
	body, err := json.Marshal(run)
	if err != nil {
		return err
	}
	ok, err := s.SetXX(ctx, runKey(run.id()), body, 0).Result()
	if err == nil && !ok {
		return fmt.Errorf("the run record no longer exists")
	}
	return err
}

func (s store) load(ctx context.Context, id string) (*Run, error) {
	body, err := s.Get(ctx, runKey(id)).Bytes()
	if errors.Is(err, redis.Nil) {
		return nil, fmt.Errorf("unknown run %s", id)
	}
	if err != nil {
		return nil, err
	}
	var run Run
	if err := json.Unmarshal(body, &run); err != nil {
		return nil, err
	}
	if run.id() != id {
		return nil, fmt.Errorf("stored run identity does not match %s", id)
	}
	return &run, nil
}

// The host lock remains held by a running Operator even if the watcher dies.
func lockRun(id string) (*os.File, error) {
	cache, err := os.UserCacheDir()
	if err != nil {
		return nil, err
	}
	dir := filepath.Join(cache, "dstack-linear", "locks")
	if err := os.MkdirAll(dir, 0700); err != nil {
		return nil, err
	}
	path := filepath.Join(dir, id+".lock")
	fd, err := syscall.Open(path, syscall.O_CREAT|syscall.O_RDWR|syscall.O_NOFOLLOW|syscall.O_CLOEXEC, 0600)
	if err != nil {
		return nil, err
	}
	file := os.NewFile(uintptr(fd), path)
	if err := syscall.Flock(fd, syscall.LOCK_EX|syscall.LOCK_NB); err != nil {
		file.Close()
		return nil, err
	}
	return file, nil
}
