# Issue Tracker: GitHub

Issues and PRDs for this repo live as GitHub Issues in `duoduo-fblc/promptbox`. Use the `gh` CLI for issue operations when GitHub access is needed.

## Conventions

- **Create an issue**: `gh issue create --title "..." --body "..."`
- **Read an issue**: `gh issue view <number> --comments`
- **List issues**: `gh issue list --state open --json number,title,body,labels,comments`
- **Comment on an issue**: `gh issue comment <number> --body "..."`
- **Apply or remove labels**: `gh issue edit <number> --add-label "..."` or `gh issue edit <number> --remove-label "..."`
- **Close an issue**: `gh issue close <number> --comment "..."`

Infer the repository from `git remote -v`; `gh` should do this automatically when run inside this clone.

## When A Skill Says "Publish To The Issue Tracker"

Create a GitHub issue in this repository.

## When A Skill Says "Fetch The Relevant Ticket"

Run `gh issue view <number> --comments`.
