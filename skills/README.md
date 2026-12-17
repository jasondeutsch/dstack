# Skills

## Skill evaluations

[NVIDIA SkillEvaluator](https://github.com/NVIDIA/SkillEvaluator) Tier 3 compares the same eval cases with and without a skill. Each skill's cases live in `evals/evals.json`. The examples below run the [Go comments skill](coding-go-comments/evals/evals.json). To evaluate another skill, pass its directory to the CLI.

### 1. Install SkillEvaluator on the host

Install [uv](https://docs.astral.sh/uv/getting-started/installation/) and install SkillEvaluator:

```sh
uv tool install --python 3.13 skillevaluator
skillevaluator --version
```

If the shell cannot find `skillevaluator`, run `uv tool update-shell` and open a new terminal.

### 2. Configure the provider and models

Make `OPENAI_API_KEY` available in your shell and select the provider:

```sh
export SKILL_EVAL_LLM_PROVIDER=openai
```

SkillEvaluator supplies default models. To choose them explicitly:

| Setting | What it selects |
| --- | --- |
| `--agent-model pi=MODEL` | The model Pi uses for both trials. Pass this to `doctor` and `tier3 evaluate` when overriding the default. |
| `SKILL_EVAL_LLM_MODEL` | The evaluator model, also used as the default judge. |
| `SKILL_EVAL_JUDGE_MODEL` | Optional judge-only override. |

Use model IDs available to your API key. For native Anthropic, export `ANTHROPIC_API_KEY`, set `SKILL_EVAL_LLM_PROVIDER=anthropic`, and use `--agent-model pi=anthropic/MODEL` if overriding the Pi model. For an OpenAI-compatible gateway, export `SKILL_EVAL_LLM_API_KEY`, set `SKILL_EVAL_LLM_PROVIDER=openai-compatible` and `SKILL_EVAL_LLM_BASE_URL`, and use the gateway's model IDs. [Providers and credentials](https://docs.nvidia.com/skills/skillevaluator/configuration)

### 3. Run one skill

Live evals require SkillEvaluator’s Tier 3 extra, a running Docker daemon, and the Docker Compose v2 plugin. Check that `docker compose version` works before running the eval. Docker Desktop includes Compose. [Docker Compose installation](https://docs.docker.com/compose/install/)

Add the extra to the base install:

```sh
uv tool install --python 3.13 --reinstall 'skillevaluator[tier3]'
```

From the Dstack root, check readiness, validate the dataset, and run the native CLI. [SkillEvaluator installation guide](https://docs.nvidia.com/skills/skillevaluator/installation)

```sh
skillevaluator doctor --agents pi --env-mode docker
skillevaluator tier3 validate skills/coding-go-comments --strict
skillevaluator tier3 evaluate skills/coding-go-comments \
  --agents pi --env-mode docker --n-attempts 1 \
  --results-dir .dependencies/skill-eval-results
```

Dataset validation makes no model calls. Evaluation runs every case in the skill by default and makes agent and judge calls. Add `--max-cases 1` for a smoke test or `--harbor-keep-jobs` to retain trial trajectories. Use `skillevaluator tier3 evaluate --help` to see all options.

Open the report path printed at the end and compare the assertion results for the two trials. A one-case run is a smoke test. [Reports and results](https://docs.nvidia.com/skills/skillevaluator/reports)

## Examples

### OpenRouter with GPT-5.4 Mini

Start with GPT-5.4 Mini for a single-skill smoke test. It supports tool calls and structured output, which suit the Pi trial and the judge. This example uses the same model for both roles. [OpenRouter model card](https://openrouter.ai/openai/gpt-5.4-mini)

Load your OpenRouter key into `OPENROUTER_API_KEY`, then run from the Dstack root, one level above `skills/`:

```sh
export SKILL_EVAL_LLM_PROVIDER=openai-compatible
export SKILL_EVAL_LLM_BASE_URL=https://openrouter.ai/api/v1
export SKILL_EVAL_LLM_API_KEY="${OPENROUTER_API_KEY:?Set your OpenRouter API key}"
export SKILL_EVAL_LLM_MODEL=openai/gpt-5.4-mini

skillevaluator tier3 evaluate skills/coding-go-comments --agents pi --env-mode docker --agent-model pi=openai/openai/gpt-5.4-mini --max-cases 1 --n-attempts 1 --results-dir .dependencies/skill-eval-results
```

In `pi=openai/openai/gpt-5.4-mini`, the first `openai/` selects the OpenAI-compatible adapter. The remainder is the exact OpenRouter model ID sent to the gateway. [Providers and credentials](https://docs.nvidia.com/skills/skillevaluator/configuration)
