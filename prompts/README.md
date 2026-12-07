# Prompt Templates

## Pi

Prompt templates turn Markdown files into reusable / commands. Use one when you want to reuse the same prompt without adding executable behavior or a larger set of supporting instructions.

A template can accept arguments and appear in command completion. Pi can load templates from personal configuration, project configuration, an explicit path, or a Pi package. Project configuration loads only after project trust is granted.

See [prompt template setup](../setup.md#prompt-templates) for package and template-only loading.

### Use the commands

Pi uses each template's filename as its slash command. Type `/` to find them in command completion. Text after the command is substituted for `$@` in the template.

```text
/brief When should we use CQRS?
/ratify This service uses PostgreSQL.
/do Summarize the checks that ran.
```

[Prompt Templates in Pi](https://docs.pi.dev/latest/prompt-templates) · [Pi settings reference](https://docs.pi.dev/latest/settings#resources)
