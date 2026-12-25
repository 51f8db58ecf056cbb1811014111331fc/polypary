# How Polypary works

Polypary reads your code as text and never runs it.

## From a file to a tree

```mermaid
flowchart TD
    file([You open a file]) --> parse["Make a card for each<br>function, class or type"]
    parse --> guess["Link the cards by name,<br>in the order the code runs"]
    guess --> draw["Number the cards,<br>put each one under its caller,<br>draw the arrows"]
    draw --> screen([You see the tree])
    guess --> ask{"Ask the type checker<br>where each name<br>is defined"}
    ask -->|"same file"| fix["Correct the links"]
    ask -->|"another file<br>of the project"| add["Add a card for it"]
    ask -->|"a library"| skip["Leave it out"]
    fix --> draw
    add --> draw
```

Linking by name takes a few milliseconds, so you see that tree first. It is redrawn when the type checker has answered.

## Type checkers

The type checkers are in the app. They don't use your settings or the versions you have installed, so you get the same tree on every Mac.

```mermaid
flowchart LR
    names["Names in the file"] --> ts["TypeScript"] & go["Go type checker"] & rust["rust-analyzer"] & ruby["Sorbet (Ruby)"]
    ts & go & rust & ruby --> places["File and line<br>of each definition"]
    bash["Bash"] --> byname["Matched by name only"]
```

If a checker crashes or needs more than 20 seconds, you keep the tree that was linked by name.

## While a file is open

```mermaid
sequenceDiagram
    actor You
    participant Window
    participant Worker as Background worker
    participant Checker as Type checker

    You->>Window: open a file
    Window->>Worker: follow this file
    Worker-->>Window: tree linked by name
    Worker->>Checker: where are these names defined?
    Checker-->>Worker: files and lines
    Worker-->>Window: checked tree
    loop every save
        Worker->>Checker: ask again
        Worker-->>Window: new tree, same spot on screen
    end
    You->>Window: open another file
    Window->>Worker: stop following the first one
```

## Updates

Polypary looks for a new version on GitHub when it starts and every 6 hours after that. If there is one, a round button takes the place of the version number. Nothing is downloaded until you click it. Point at the button to see the old and the new version. While the update downloads, a ring around the button fills up, and a click cancels the download. After that, click the button again to restart into the new version, or just quit and Polypary installs it on the way out.

Every update is signed. The app has the public key and refuses an update that was signed with another one.

`release.sh` builds the disk image, the update and `latest.json`, which tells installed apps about the new version. All three have to be on the release. The private key is in `~/.config/polypary/update-key`. Keep a backup, because installed apps can't update without it.

The install window's look is in `assets/disk-image`: the background picture and `DS_Store`, where Finder keeps the window size and icon positions. To change the layout, arrange the window on a writable disk image named Polypary, eject it, and copy its `.DS_Store` here. Make that image in a neutral folder such as `/private/tmp/polypary-image`, because Finder saves the folder's path in the file.

## Where the code is

Every feature has a folder in `src/features`, with its tests. Code that several features need is in `src/shared`.

```mermaid
flowchart TD
    app["app<br>window, toolbar, shortcuts"]
    app --> welcome["welcome<br>start screen"]
    app --> files["files<br>side panel"]
    app --> tabs["tabs<br>open files"]
    app --> canvas["canvas<br>draws the tree, zooms"]
    app --> editor["editor<br>opens your editor"]
    app --> updates["updates<br>installs new versions"]
    app --> loading["loading<br>background worker"]
    loading --> reading["reading<br>code to cards and links"]
    loading --> resolving["resolving<br>asks the type checkers"]
    loading --> board["board<br>order, layout, arrows"]
    tabs --> canvas
    canvas --> board
    board --> reading
```

A new language needs two files in `src/features/reading`. The one in `cards` says what becomes a card, and the one in `rules` says what counts as a call, a loop or a condition.
