# Prompt Templates

## Pi

Prompt templates turn Markdown files into reusable / commands. Use one when you want to reuse the same prompt without adding executable behavior or a larger set of supporting instructions.

A template can accept arguments and appear in command completion. Pi can load templates from personal configuration, project configuration, an explicit path, or a Pi package. Project configuration loads only after project trust is granted.

### Try the templates for one session

From the project you want to work in, run the following command with the actual path to your dstack checkout.

```sh
DSTACK_DIR="/absolute/path/to/dstack"
pi --prompt-template "$DSTACK_DIR/prompts/brief.md" \
   --prompt-template "$DSTACK_DIR/prompts/ratify.md" \
   --prompt-template "$DSTACK_DIR/prompts/do.md"
```

### Load the templates automatically

The dstack package declares the bundled templates. Use the [Pi package setup](../docs/setup.md#load-automatically-with-plain-pi) to load the templates with dstack, then [check command completion](../docs/setup.md#verify-the-session). To use the templates by themselves, configure their paths directly.

Add the template paths to the `prompts` array in `~/.pi/agent/settings.json`, or in `$PI_CODING_AGENT_DIR/settings.json` if you use a custom Pi agent directory. Merge the entries into your existing settings and replace the example paths with actual absolute paths.

```json
{
  "prompts": [
    "/absolute/path/to/dstack/prompts/brief.md",
    "/absolute/path/to/dstack/prompts/ratify.md",
    "/absolute/path/to/dstack/prompts/do.md"
  ]
}
```

For project-only use, put the same entries in the target project's `.pi/settings.json`. Pi loads them after you trust the project. List individual files so Pi discovers only the templates you want. Restart Pi or run `/reload` in an open session after changing the settings.

### Use the commands

Pi uses each template's filename as its slash command. Type `/` to find them in command completion. Text after the command is substituted for `$@` in the template.

```text
/brief When should we use CQRS?
/ratify This service uses PostgreSQL.
/do Summarize the checks that ran.
```

[Prompt Templates in Pi](https://docs.pi.dev/latest/prompt-templates) · [Pi settings reference](https://docs.pi.dev/latest/settings#resources)
