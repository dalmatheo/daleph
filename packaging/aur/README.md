# AUR Packaging

Each Daleph component has its own independent AUR package repository (`daleph-bar`, `daleph-launcher`, `daleph-greeter`) plus the `daleph` meta-package.

## GitHub Actions Setup

Configure the following repository secrets in GitHub Settings -> Secrets and variables -> Actions:

- `AUR_SSH_PRIVATE_KEY`: Ed25519 or RSA private key whose public key is added to your AUR account
- `AUR_USERNAME`: git commit author name used when pushing `.SRCINFO` / `PKGBUILD` updates (optional, defaults to `dalmatheo`)
- `AUR_EMAIL`: git commit author email (optional, defaults to `<github-actor>@users.noreply.github.com`)

Make sure each AUR package base (`daleph-bar`, `daleph-launcher`, `daleph-greeter`, `daleph`) exists on `aur.archlinux.org` before triggering `.github/workflows/aur.yml`. If `AUR_SSH_PRIVATE_KEY` is not set, releases still publish to GitHub and skip the AUR push cleanly.
