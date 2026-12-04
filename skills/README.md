# Skills

## Skill evaluations

[NVIDIA SkillEvaluator](https://github.com/NVIDIA/SkillEvaluator) runs each Tier 3 case in two fresh sessions using the same model and prompt. One session has the target skill, and the other is the baseline. The report shows how the skill affected the scores on those cases.

Eval datasets live beside their skill under `evals/evals.json`. Each case supplies a realistic prompt, a description of a successful output, optional input files, and assertions that apply to both sessions. Start with the [Go comments case](coding-go-comments/evals/evals.json), which asks for a doc comment and grades it against the function’s actual behavior. See the [Agent Skills evaluation guide](https://agentskills.io/skill-creation/evaluating-skills).

### Install and validate

From the dstack repo root, use Python 3.12–3.14 and Git. Install the [pinned Pi-capable source revision](../scripts/requirements-skill-evals.txt) in the repo’s ignored `.dependencies/` directory.

```sh
python3.12 -m venv .dependencies/skillevaluator
.dependencies/skillevaluator/bin/python -m pip install -r scripts/requirements-skill-evals.txt
.dependencies/skillevaluator/bin/skillevaluator tier3 validate skills/coding-go-comments --strict
```

Use an installed Python in the supported range if its executable has a different name. Dataset validation makes no model calls and requires no provider credentials.

### Run a paired Pi evaluation

Local mode uses the Pi executable on `PATH` with SkillEvaluator’s OS sandbox. It uses Seatbelt on macOS and Bubblewrap on Linux. Install Pi 1.7.0 under `.dependencies/` with Node.js 22.19+ for these trials. The sandbox can run the npm executable directly. The standard Pi installer’s managed launcher can fail the sandbox’s version check. [Pi and sandbox requirements](https://docs.nvidia.com/skills/skillevaluator/agents-and-sandboxes#experimental-pi)

```sh
npm install --prefix .dependencies/skill-eval-pi --ignore-scripts \
  @earendil-works/pi-coding-agent@1.7.0
```

The example uses OpenAI. Make an OpenAI API key available in the shell as `OPENAI_API_KEY` and set `SKILL_EVAL_PI_MODEL` to an OpenAI model ID your account can use. SkillEvaluator starts isolated sessions and takes credentials from the environment. Both trials and judging make provider calls. See [provider configuration](https://docs.nvidia.com/skills/skillevaluator/configuration) for Anthropic, OpenAI-compatible endpoints, and judge model selection.

```sh
export SKILL_EVAL_LLM_PROVIDER=openai
export PATH="$PWD/.dependencies/skill-eval-pi/node_modules/.bin:$PATH"
evaluator=.dependencies/skillevaluator/bin/skillevaluator
agent_model="pi=${SKILL_EVAL_PI_MODEL:?Set SKILL_EVAL_PI_MODEL to the Pi model ID}"

"$evaluator" doctor --agents pi --env-mode local --agent-model "$agent_model" &&
"$evaluator" tier3 evaluate skills/coding-go-comments \
  --agents pi --env-mode local --agent-model "$agent_model" \
  --n-attempts 1 --n-concurrent 1 --harbor-keep-jobs \
  --results-dir .dependencies/skill-eval-results
```

The evaluator prints report paths. Inspect the two outputs and the assertion evidence before interpreting the score difference. The single Go comments case is a smoke test. For a broader comparison, add more cases, including prompts that should leave the skill dormant, then keep the cases, models, and tool environment fixed across revisions. The sample writes reports and retained trajectories to the ignored results directory. [Reports and results](https://docs.nvidia.com/skills/skillevaluator/reports)
