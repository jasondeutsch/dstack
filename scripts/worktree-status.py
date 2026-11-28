#!/usr/bin/env python3
"""Operator entry point; canonical implementation is bundled with the worktree-status skill."""
from pathlib import Path
import runpy

if __name__=='__main__':
    runpy.run_path(str(Path(__file__).resolve().parents[1]/'skills/worktree-status/scripts/worktree-status.py'),run_name='__main__')
