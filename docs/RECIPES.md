# Recipes

A recipe is a reusable YAML workflow: instructions, prompt, extensions,
parameters and settings. Hatboo reads recipes from:

1. The current directory and `HATBOO_RECIPE_PATH` (legacy `GOOSE_RECIPE_PATH`), separated by
   `;` on Windows or `:` elsewhere.
2. `<config>/recipes` and `.hatboo/recipes`.
3. Legacy `.goose/recipes` and the `.agents/recipes` convention.

## Commands

```powershell
hatboo recipe list
hatboo recipe validate <file>
hatboo recipe print <name>
hatboo recipe open <name>          # open in the default app
hatboo recipe deeplink <name>      # hatboo://recipe/... URL
```

Run a recipe as a prompt source:

```powershell
hatboo run --recipe <name>
```

## Minimal recipe

```yaml
version: 1.0.0
title: Review a diff
description: Reviews the current git diff
instructions: |
  Review the diff for correctness and style.
prompt: |
  Review this repository's uncommitted changes.
extensions:
  - type: builtin
    name: developer
```

Templates are Minijinja: `{{ param }}` placeholders are filled from
`parameters` (or the CLI), and `{% include %}` / `{% extends %}` compose
recipes. Subrecipes let one recipe call another.

## Scheduled recipes

`hatboo schedule add` stores a recipe and runs it on a cron schedule; see
`hatboo schedule --help`.
