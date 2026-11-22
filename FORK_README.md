# FORK README

A fork of [wealthfolio/wealthfolio](https://github.com/wealthfolio/wealthfolio)
at [PooM97/wealthfolio](https://github.com/PooM97/wealthfolio): an upstream
release plus a few personal changes, one commit each, listed with their reasons
in [FORK_CHANGELOG.md](FORK_CHANGELOG.md). Everything else is upstream, so
upstream's [README.md](README.md) and [docs/](docs/) still apply.

## Branches

| Branch                                 | What it is                                                                                                                                   |
| -------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `fork/<upstream-tag>`                  | What you build, run and deploy: the upstream release tag plus the fork's commits, one per entry in [FORK_CHANGELOG.md](FORK_CHANGELOG.md).   |
| `main`                                 | A mirror of upstream, kept so fetches and comparisons work. Never commit to it.                                                              |
| `fix/…`, `feat/…`, `chore/…`, `docs/…` | Work in progress, cut from the current fork branch and squashed back onto it. Upstream's own naming; `fork/` is the only one this fork adds. |

- The tag in the name is the upstream release the branch sits on, which is what
  makes `git log v3.13.1..fork/v3.13.1` mean "everything the fork adds". Tags
  come from upstream: `git fetch upstream --tags`.
- One fork branch per upstream release. Moving to `v3.14.0` creates
  `fork/v3.14.0` by rebasing `fork/v3.13.1` onto the new tag, and leaves
  `fork/v3.13.1` exactly as it was — so a bad release is one `git checkout` and
  a rebuild away from being undone. Nothing is ever force-pushed.
- Not sure which branch is current? `git branch --list 'fork/*'` locally, or
  `git branch -r --list 'origin/fork/*'` on the remote; the newest upstream
  version is the live one.
- A fork branch is only ever rebuilt, never edited in place: changes land on it
  as single commits, each with its changelog entry.

## Set up a clone

```bash
git remote add upstream https://github.com/wealthfolio/wealthfolio.git
git config rerere.enabled true   # reuse conflict resolutions across rebases
pnpm hooks:install               # CI-equivalent checks on git push
git checkout fork/v3.13.1
```

## Run it with Docker

1. Be on the fork branch — building from `main` gives you plain upstream.
2. Build. The commit goes in as a build argument because `.git` is excluded
   from the build context, and without it About cannot show which build this is:

   ```bash
   docker build --build-arg WF_GIT_COMMIT="$(git rev-parse --short=8 HEAD)" \
     -t wealthfolio:latest .
   ```

3. Run upstream's [`compose.yml`](compose.yml), which brings the hardening and
   the healthcheck, plus [`compose.fork.yml`](compose.fork.yml), the fork's
   override pointing at the image you just built:

   ```bash
   docker compose --env-file .env.docker -f compose.yml -f compose.fork.yml up -d
   ```

4. Open Settings → About and check the hash matches the branch you built.

After any code change, repeat steps 2 and 3 — `up -d` alone never rebuilds:

```bash
docker build --build-arg WF_GIT_COMMIT="$(git rev-parse --short=8 HEAD)" -t wealthfolio:latest . \
  && docker compose --env-file .env.docker -f compose.yml -f compose.fork.yml up -d
```

- `.env.docker` holds `WF_SECRET_KEY`, `WF_AUTH_PASSWORD_HASH` and the rest —
  see **Docker → Configuration** in [README.md](README.md) and
  [docs/self-host/README.md](docs/self-host/README.md).
- Data lives in `./data` beside the compose files — the fork override swaps
  upstream's named volume for a bind mount — and survives rebuilds.
- `pull_policy: never` in the override means a missing local build fails loudly
  instead of quietly falling back to upstream's published image.
- [`compose.dev.yml`](compose.dev.yml) also builds from source, but relaxes the
  hardening and disables auth — for local poking, not for your real data.

## Build here, run on another machine over SSH

How to get a build onto the machine that actually serves it — a NAS, a mini
PC, a home server — without publishing the image anywhere. The image travels
as a file: `docker save` here, over SSH, `docker load` there, then Compose
starts it on the target.

This keeps the slow Rust compile on the machine that has the CPU for it, needs
no registry account or image hosting, and leaves the configuration where it is
used: Compose runs on the target against the target's own `.env.docker`, so the
secret key and password hash never exist on this machine.

The target needs exactly three things:

- **Docker with the Compose v2 plugin.** `compose.fork.yml` uses `pull_policy`,
  which the old standalone `docker-compose` script does not understand.
- **SSH that never prompts.** The deploy pipes a few hundred MB through the
  connection and runs unattended, so password prompts are not an option: copy
  your key once with `ssh-copy-id user@target` (or append it to
  `~/.ssh/authorized_keys` there).
- **An account allowed to use Docker.** Either root, or a user in the `docker`
  group — `sudo usermod -aG docker user` on the target, then log out and back
  in for it to take effect.

No checkout, no Rust or Node toolchain, no registry login.

The target's details live in `.env.deploy`, from the tracked template
[`.env.deploy.example`](.env.deploy.example) — target, image tag, CPU, branch.
Copy it once and edit it; `.env.*` is gitignored, so your real host stays on
this machine:

```bash
cp .env.deploy.example .env.deploy
```

Load it at the start of a deploy session — every command below reads these, so
pointing at a different machine is one edit in one file:

```bash
source .env.deploy
```

Then check the target is ready:

```bash
ssh "$TARGET" 'docker compose version && docker ps >/dev/null && echo ready'
```

Once:

```bash
ssh "$TARGET" "mkdir -p $APP_DIR/data"
# the container runs as 1000:1000, so the data directory must belong to it:
ssh "$TARGET" "sudo chown -R 1000:1000 $APP_DIR/data"
scp compose.yml compose.fork.yml "$TARGET:$APP_DIR/"
```

Then write the target's `.env.docker`. Do it there, in an interactive session,
so the password and the generated secret never pass through this machine's
shell history. Needs `openssl` and `argon2` on the target
(`sudo apt install argon2`):

```bash
ssh "$TARGET"          # then, on the target:
cd <$APP_DIR>          # the value you set in .env.deploy
umask 077
read -rsp 'App password: ' PASSWORD; echo
{
  printf 'WF_SECRET_KEY=%s\n' "$(openssl rand -base64 32)"
  printf "WF_AUTH_PASSWORD_HASH='%s'\n" "$(printf '%s' "$PASSWORD" | argon2 "$(openssl rand -hex 8)" -id -e)"
  printf 'WF_CORS_ALLOW_ORIGINS=%s\n' 'http://192.168.1.20:8088'
} > .env.docker
unset PASSWORD
```

Two things that silently break this file: the hash must stay in single quotes,
because Compose reads a bare `$` as interpolation, and
`WF_CORS_ALLOW_ORIGINS` must be the origin you actually type in the browser,
port included.

Per deploy:

1. Check out the branch you want to build and deploy — a fork branch, or a
   work branch when trying something out:

   ```bash
   git checkout <branch>
   ```

2. Build for the target's CPU:

   ```bash
   docker buildx build --platform "$PLATFORM" \
     --build-arg WF_GIT_COMMIT="$(git rev-parse --short=8 HEAD)" \
     -t "$IMAGE" --load .
   ```

3. Send the image across — nothing is written to disk on either side:

   ```bash
   docker save "$IMAGE" | ssh "$TARGET" 'docker load'
   ```

4. Start it on the target, where the compose files and `.env.docker` live:

   ```bash
   ssh "$TARGET" "cd $APP_DIR && docker compose --env-file .env.docker -f compose.yml -f compose.fork.yml up -d"
   ```

> **Note.** Re-`scp` the compose files when upstream changes `compose.yml` —
> worth a look at each release rebase; `.env.docker` belongs to the target and
> stays untouched. After the deploy, check Settings → About: the hash proves
> the new image is the one serving.

## Run the desktop app or web mode

Nothing fork-specific, so follow upstream's [README.md](README.md): **Getting
Started → Prerequisites** and **Building from Source** for the desktop app
(`pnpm tauri dev`), **Web Mode** for the browser plus a local Axum server
(`pnpm dev:web`). Both build from the checkout and read the commit out of `.git`
by themselves — no build argument, unlike Docker. Just be on the fork branch.

## Make a change

1. Branch off the fork branch, named the way upstream names theirs — `fix/`,
   `feat/`, `chore/`, `docs/`. `fork/` is the only naming this fork adds.
2. Write the change, and its entry in [FORK_CHANGELOG.md](FORK_CHANGELOG.md):
   newest first, on **why** it exists, since the commit already shows the code.
3. Run the checks — **Development Setup** in [CONTRIBUTING.md](CONTRIBUTING.md)
   for the commands, **Validation by change** in [AGENTS.md](AGENTS.md) for what
   this kind of change actually needs — plus the entry's own **Verify** line.
4. Squash it onto the fork branch as one commit carrying its changelog entry, so
   the two always travel together.

## Move to a new upstream release

For example `v3.13.1` → `v3.14.0`:

```bash
git fetch upstream --tags
git checkout -b fork/v3.14.0 fork/v3.13.1
git rebase --onto v3.14.0 v3.13.1 fork/v3.14.0
```

Each release gets its own branch, so the previous one stays as it was for
rollback and nothing is force-pushed.

The rebase replays the fork's commits one at a time. For each one that stops on
a conflict, read its entry in [FORK_CHANGELOG.md](FORK_CHANGELOG.md):

1. If upstream now does the same thing, `git rebase --skip` — the change and its
   entry both drop out.
2. Otherwise resolve it with the commit's own diff as the guide
   (`git show <commit>`), keeping upstream's changes and re-applying the fork's.

A change can apply cleanly and still be redundant, so afterwards check every
entry's **Drop it when** line and remove the ones upstream now covers with
`git rebase -i v3.14.0`, deleting the entry in the same commit. Then run every
remaining entry's **Verify** line — the point is proving the fork's changes
still do what they claim on upstream's new code — and push:

```bash
git push origin fork/v3.14.0
```

## See what the fork changes

```bash
git log --oneline v3.13.1..fork/v3.13.1   # the commits
git diff v3.13.1..fork/v3.13.1            # the code
```

[FORK_CHANGELOG.md](FORK_CHANGELOG.md) says why each one is there. It lists only
what the current fork branch still carries: when a change is dropped during a
rebase, its entry goes with it.
