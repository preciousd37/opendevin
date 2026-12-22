<h1 align="center">Opendevin - Open Source Terminal Coding Agent for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-4c9a2a?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><i>Opendevin - terminal coding agent, sandboxed code execution, multi-step task solver, model-agnostic LLM</i></p>

<p align="center"><img src="./assets/cover.png" alt="Opendevin on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://preciousd37.github.io/opendevin/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

The user is a backend engineer at a small research lab, running Opendevin on a Windows 11 workstation for about eight months. Most days it handles scaffolding, test fixes, and dependency upgrades across two Python repositories while the user reviews diffs.

## Opening question

> Q: What does a normal day with Opendevin actually look like for you?
​
Most mornings start with a plain-language task in the terminal: bump a library, repair the failing tests, summarize what changed. Opendevin plans the steps, runs commands inside its sandboxed workspace, and hands back a diff. The user reads that diff before anything touches the real branch. That review loop is the whole habit.
​
## On the workflow

> Q: How do you start a project in Opendevin?

Point it at the repository directory and let it index the tree first. The user usually opens a session, sets the workspace path, and picks the model from the config before typing a task. Keeping one session per repo avoids the agent wandering into unrelated folders. The first task is often just "map the test layout and report back".
​
> Q: What happens in the middle of a long working session?

Long tasks get split. The user watches the step log as Opendevin runs commands, and interrupts when a plan drifts. Sandboxed execution matters here: a bad `pytest` invocation or a stray `rm` stays contained. Re-prompting with the failing output pasted back in is faster than restarting the session from scratch.

> Q: How do you wrap up and hand work off?
​
Finish by asking for a summary of every file touched and why. The user exports the diff, runs the full test suite locally one more time, and commits by hand. Opendevin's own summary is treated as a starting point for the commit message, never as the final word.

## Hot takes

| Topic | Hot take |
|---|---|
| Model choice | worth switching per task, not per mood |
| Sandboxing | non-negotiable, never disable it |
| Long sessions | overrated, split tasks instead |
| Prompt length | shorter prompts win most days |
| Diff review | worth learning early, skip nothing |

## Closing question

> Q: What would you tell someone starting with Opendevin today?

Set a hard rule from day one: Opendevin never commits or pushes on its own. The user keeps every write to version control manual, reviews the diff, and only then commits. That single setting turns the agent from a risk into a tool you can actually leave running.

## Notes

Opendevin is an open source project distributed under its own license; Windows is a trademark of Microsoft Corporation. Model providers referenced in configuration are the property of their respective owners. Behavior depends on the version and model you configure.

<!-- m:b6ca03c13a -->

