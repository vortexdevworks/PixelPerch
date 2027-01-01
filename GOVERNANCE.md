# How PixelPerch is run

PixelPerch is a small project with one maintainer and many contributors. This
page says who decides what, and how.

## Who does what

- **The maintainer**, [@Rover1218](https://github.com/Rover1218), decides what
  goes into PixelPerch, tests and merges pull requests, answers security
  reports and makes the releases. Only the maintainer can change the `main`
  branch, sign updates and publish to the Microsoft Store.
- **Contributors** are everyone who reports a bug, translates, suggests an idea
  or opens a pull request. You don't need permission to start. Contributors are
  thanked by name in the release notes.

There is no second maintainer yet. If the project needs one, the maintainer
will ask someone who has helped well for a while, and this page will name them.

## How decisions are made

- Bugs and ideas are discussed in public, in
  [issues](https://github.com/Rover1218/PixelPerch/issues) and
  [discussions](https://github.com/Rover1218/PixelPerch/discussions).
- The maintainer listens, then decides. An idea is more likely to be taken when
  it helps many people, keeps PixelPerch small and fast, and doesn't break
  whenever Windows updates.
- When the answer is no, the issue says why. Bigger decisions are listed in the
  wiki, under
  [Ideas and decisions](https://github.com/Rover1218/PixelPerch/wiki/Ideas-and-decisions).
- A decision can change. New facts are welcome in the same issue.

## How a change gets in

1. A pull request does one thing and names its issue.
   [CONTRIBUTING.md](CONTRIBUTING.md) has the details.
2. The maintainer reads the code, runs the tests and tries the change on a real
   PC.
3. If all is well it is merged, and goes out with the next release.

Files that sign or pack a release are changed only by the maintainer.

## Releases

- A new version comes out about once a week, sooner for a serious problem.
- Installed copies from GitHub accept an update only when it is signed with
  PixelPerch's own key. Only the maintainer holds that key, and it is never in
  this repository.
- Every release lists its changes on the
  [releases page](https://github.com/Rover1218/PixelPerch/releases).

## Security

Problems are reported in private, as [SECURITY.md](SECURITY.md) explains. The
maintainer checks the report, fixes it and releases the fix. The report can then
be made public, with credit to the person who found it if they'd like.

## Money

The version on GitHub is free and stays free. The Microsoft Store's copy costs a
small one-time price and has the same features. Sponsors help pay for the work;
they don't decide what gets built or merged.

## Behaviour

Everyone follows the [code of conduct](CODE_OF_CONDUCT.md). The maintainer looks
at reports and keeps them private.

## If the maintainer stops

PixelPerch is under the [MIT licence](LICENSE), so anyone may carry it on under
its terms. If the maintainer has to stop, they will say so in the README.

## Changing this page

Suggest a change with an issue or a pull request, like any other.
