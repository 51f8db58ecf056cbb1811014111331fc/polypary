<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/logo-dark.webp">
    <img src="media/logo-light.webp" alt="Polypary" width="250">
  </picture>
</p>

<p align="center"><b>See your code as a graph, in the order it runs.</b></p>

<p align="center">
  <a href="https://github.com/sandcurl/polypary/releases/latest"><img src="https://img.shields.io/github/v/release/sandcurl/polypary?color=blue" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Rust-2024%20edition-blue?logo=rust&logoColor=white" alt="Rust 2024 edition">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-blue" alt="License: GPL-3.0"></a>
</p>

<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="media/alpha-dark.svg"><img src="media/alpha-light.svg" alt="In alpha. Watch the repository for updates"></picture>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/hero-dark.webp">
    <img src="media/hero-light.webp" width="75%" alt="A tour of Polypary: a file turning into a tree in the order it runs, following a call into another file, the steps that lead to a card, the kinds of arrows, five languages and a 4,292-line file">
  </picture>
</p>

Polypary draws a code file as a graph. Every function is a card with arrows to the functions it calls, and you read it from top to bottom. Use it to read code you didn't write.

## Features

<table>
<tr>
<td width="50%" valign="top">
<h3>Run order</h3>
<p>Functions are often written in a different order than they run. Polypary sorts them and numbers them from 1.</p>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="media/order-dark.webp">
<img src="media/order-light.webp" alt="Each block of main.ts is dragged out of the file to its place in the tree, and an arrow is drawn to it from the block that calls it">
</picture>
</td>
<td width="50%" valign="top">
<h3>Calls into other files</h3>
<p>Calls to your other files get a card too. Click one and that file opens in a new tab, at the right function.</p>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="media/calls-dark.webp">
<img src="media/calls-light.webp" alt="Clicking pour, which lives in cup.ts, and cup.ts opening in a new tab">
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<h3>Path to a card</h3>
<p>Click a card and everything that leads to it stays bright while the rest fades.</p>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="media/flow-dark.webp">
<img src="media/flow-light.webp" alt="Clicking grind: the path from on load through brew stays bright and the other branch fades">
</picture>
</td>
<td width="50%" valign="top">
<h3>Kinds of arrows</h3>
<p>Calls in a loop, behind a condition, in a callback, deferred or in a goroutine are drawn differently. Hover a call to see which arrow belongs to it.</p>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="media/arrows-dark.webp">
<img src="media/arrows-light.webp" alt="Hovering three calls in main.go: one in a loop, one behind a condition and one goroutine">
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<h3>Five languages</h3>
<p>Rust, Go, TypeScript, Ruby and Bash. The language servers come with the app, so you don't have to install them.</p>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="media/languages-dark.webp">
<img src="media/languages-light.webp" alt="Switching between a Go, a Bash, a Ruby and a Rust file and a TypeScript file in the side panel">
</picture>
</td>
<td width="50%" valign="top">
<h3>Long files</h3>
<p>This is server.go from Go's HTTP package, all 4,292 lines of it, zoomed out.</p>
<picture>
<source media="(prefers-color-scheme: dark)" srcset="media/big-dark.webp">
<img src="media/big-light.webp" alt="Zooming out from the first card of server.go until the whole file is in view">
</picture>
</td>
</tr>
</table>

## Install

Polypary runs on Macs with Apple silicon and macOS 13 or later.

<a href="../../releases/latest/download/Polypary.dmg"><picture><source media="(prefers-color-scheme: dark)" srcset="media/download-dark.svg"><img src="media/download-light.svg" alt="Download for Mac"></picture></a>

1. Open `Polypary.dmg` and drag Polypary onto Applications.
2. Open Polypary. macOS blocks it the first time because the app isn't notarized.
3. In System Settings, go to Privacy & Security and click Open Anyway. You only have to do this once.

<details>
<summary>Build it from source</summary>

You need [Rust](https://rustup.rs), [Go](https://go.dev/dl/) and Xcode.

```sh
cargo install --locked --git https://github.com/anomalyco/rune --rev 6e57ad774e94b3409cd24ba138678b43e7e9ff5a rune-cli
./servers/fetch.sh
rune bundle
open target/bundle/Polypary.app
```

</details>

## Updates

When a new version is out, a button with a blue dot takes the place of the version number. Nothing is downloaded until you click it. When the download is done, click it again to restart into the new version. If you quit instead, the update you downloaded is installed as Polypary closes.

## Getting started

1. Click "See an example" to try it on a small coffee shop project, or press <kbd>cmd</kbd> + <kbd>O</kbd> to open your own file or folder.
2. Start at card 1 and follow the numbers down.
3. Keep it open while you or an agent edit the file. It redraws every time the file is saved.

Polypary doesn't edit your code or send it anywhere. It does check GitHub for new versions of itself. There are some diagrams of the insides in [how it works](HOW-IT-WORKS.md).

---

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/logo-dark.webp">
    <img src="media/logo-light.webp" alt="Polypary" width="200">
  </picture>
</p>

<p align="center"><a href="https://discord.gg/2agv2m55T"><picture><source media="(prefers-color-scheme: dark)" srcset="media/discord-dark.svg"><img src="media/discord-light.svg" alt="Join us on Discord"></picture></a><a href="https://github.com/sandcurl/polypary/issues/new?template=bug.yml"><picture><source media="(prefers-color-scheme: dark)" srcset="media/bug-dark.svg"><img src="media/bug-light.svg" alt="Report a bug"></picture></a><a href="https://github.com/sandcurl/polypary/issues/new?template=feature.yml"><picture><source media="(prefers-color-scheme: dark)" srcset="media/feature-dark.svg"><img src="media/feature-light.svg" alt="Request a feature"></picture></a><a href="LICENSE"><picture><source media="(prefers-color-scheme: dark)" srcset="media/license-dark.svg"><img src="media/license-light.svg" alt="GPL-3.0 license"></picture></a></p>

<p align="center">The bundled tools keep <a href="licenses/README.md">their own licenses</a>.</p>
