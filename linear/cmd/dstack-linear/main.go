package main

import (
	"context"
	"errors"
	"flag"
	"fmt"
	"os"
	"os/signal"
	"syscall"

	"dstack/linear/internal/watcher"
)

func main() {
	ctx, cancel := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer cancel()
	if err := run(ctx, os.Args[1:]); err != nil {
		fmt.Fprintln(os.Stderr, err)
		if errors.Is(err, context.Canceled) || ctx.Err() != nil {
			os.Exit(130)
		}
		os.Exit(1)
	}
}

func run(ctx context.Context, args []string) error {
	flags := flag.NewFlagSet("dstack-linear", flag.ContinueOnError)
	config := flags.String("config", "config.yaml", "path to the watcher configuration")
	flags.Usage = func() {
		fmt.Fprintln(flags.Output(), "Usage: dstack-linear [-config path] login | watch <route> | resume <run-id>")
		flags.PrintDefaults()
	}
	if err := flags.Parse(args); err != nil {
		if errors.Is(err, flag.ErrHelp) {
			return nil
		}
		return err
	}
	login := flags.NArg() == 1 && flags.Arg(0) == "login"
	if !login && (flags.NArg() != 2 || (flags.Arg(0) != "watch" && flags.Arg(0) != "resume")) {
		flags.Usage()
		return fmt.Errorf("expected a route or run ID")
	}
	if login {
		return watcher.Login(ctx, *config, os.Stdout)
	}
	cfg, err := watcher.LoadConfig(*config)
	if err != nil {
		return fmt.Errorf("load config: %w", err)
	}
	w := watcher.Watcher{Config: cfg, Log: os.Stdout}
	if flags.Arg(0) == "watch" {
		return w.Watch(ctx, flags.Arg(1))
	}
	return w.Resume(ctx, flags.Arg(1))
}
