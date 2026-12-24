# How changes go in

- Every feature or fix gets its own branch and a pull request into `main`. Nothing is pushed straight to `main`.
- Before opening one: `.tools/ptest.sh` for the game, and `./build-web.sh shots/staging && .tools/webcheck.sh` if the browser version changed.
- Say in the pull request what changes for the player, and take finished items off `BACKLOG.md` in the same branch.
- GitHub tests and builds every branch. Merging into `main` publishes to GitHub Pages.
- To release: raise `version` in `Cargo.toml` through a pull request, then tag that commit on `main`, such as `git tag v0.2.0 && git push origin v0.2.0`.
  GitHub builds every download and attaches it to a release. The tag has to match the version.
