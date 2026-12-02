# 👨‍💻 I'm [Hieu Doan][hieudoanm]

![OpenGraph](./assets/branding/svg/og.svg)

[![CI](https://github.com/hieudoanm/hieudoanm/actions/workflows/ci.yaml/badge.svg)](https://github.com/hieudoanm/hieudoanm/actions/workflows/ci.yaml)

I'm a **software engineer** by background, fascinated by the intersection of **technology, science, and creativity**. That curiosity has led me to pursue an MSc in Cognitive Neuroimaging and Data Science (Computational Neuroscience) at the University of Birmingham, where I'm exploring how **data and computational methods** can help us better understand the **human brain**.

Beyond academia, I enjoy **building tools** that make everyday life a little better. I'm particularly interested in **data science and machine learning with Rust**, exploring how to turn computational ideas into practical, well-engineered software. My interest in **graphic design and vector art** brings another dimension to this process: finding simple, thoughtful ways to turn ideas into something tangible.

Find me at [Resume][resume] · [LinkedIn][linkedin] · [Twitter][twitter]

Buy me a Coffee on [Ko-fi][kofi].

<!-- Profile -->

[hieudoanm]: https://hieudoanm.github.io
[resume]: https://hieudoanm.github.io/resume
[linkedin]: https://www.linkedin.com/in/hieudoanm/
[twitter]: https://x.com/hieudoanm
[kofi]: https://ko-fi.com/hieudoan

## Projects

All public projects — data science, applications, showcase, and companion
apps — are catalogued on the [projects page][projects].

[projects]: https://hieudoanm.github.io/projects/

## Open Contribution

1. 🧪 [OpenSesame][opensesame] — Contributed to the open-source experiment builder for the behavioral and neuroscience sciences
   - [PR #837][opensesame.pr.837]: Added a `macos-installer.sh` script — the official DMG is Intel-only, so the script installs OpenSesame from PyPI into a venv with an `OpenSesame.app` launcher, working natively on Apple Silicon
   - [PR #838][opensesame.pr.838]: Fixed the `help extension`/`help plugin` commands in the embedded browser: a `==` comparison left `folder` undefined, raising `NameError` when opening help files
   - [PR #839][opensesame.pr.839]: Added GitHub Actions CI — a pytest matrix (ubuntu/macos × py3.10/3.13) plus codespell, which previously only ran on a stale branch
   - [PR #841][opensesame.pr.841]: Fixed the General tab's disable-garbage-collection/bold/italic checkboxes being saved as Python `True`/`False` instead of `'yes'`/`'no'` strings — GC was never actually disabled and the checkboxes appeared unchecked on reopen; added `yes_no_to_bool()` so legacy experiments keep working
   - [PR #842][opensesame.pr.842]: Added headless regression tests for response, feedback and sound items — whole item types (`mouse_response`, `feedback`, `sampler`, `synth`, `form_*` plugins) previously had 0% coverage, which is how recent bugs shipped untested
   - [PR #843][opensesame.pr.843]: Added GUI widget tests (offscreen Qt) and fixed `QtItemStore.rename()` calling a nonexistent `notify()` on its failure paths — renaming a missing item raised `AttributeError` instead of showing the intended notification

[opensesame]: https://github.com/open-cogsci/OpenSesame
[opensesame.pr.837]: https://github.com/open-cogsci/OpenSesame/pull/837
[opensesame.pr.838]: https://github.com/open-cogsci/OpenSesame/pull/838
[opensesame.pr.839]: https://github.com/open-cogsci/OpenSesame/pull/839
[opensesame.pr.841]: https://github.com/open-cogsci/OpenSesame/pull/841
[opensesame.pr.842]: https://github.com/open-cogsci/OpenSesame/pull/842
[opensesame.pr.843]: https://github.com/open-cogsci/OpenSesame/pull/843
