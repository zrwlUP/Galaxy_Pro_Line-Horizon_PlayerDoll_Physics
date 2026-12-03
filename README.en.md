![alt](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/logo.png?raw=true)

🇨🇳 [中文](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/README.md)
🇺🇸 [English](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/README.en.md)
🇷🇺 [Русский язык](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/README.ru.md)
🇯🇵 [日本語](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/README.ja.md)

# Galaxy Pro Line, never ending!

By the way, Horizon's GitHub repository is gone, so I probably won't be maintaining this project for a while.

>⚠️ This includes AI-generated code, but that has nothing to do with the ragdoll physics of the Fabric version *No End By Murder* — it was purely out of necessity for the interfaces.

Horizon had no ragdoll physics to begin with, but I still did my best to implement it — there were simply far too many gaps in the API, and the development documentation was the kind that most people probably can't even read.

Since I honestly couldn't make sense of Horizon, I had to bring AI in to help complete the development work.

For the Fabric version I actually chose not to grant a license (ARR), but given how bad Horizon's own environment is, this one is public (Apache 2.0), and I hope you'll take it further, as long as you're willing.

---

# Galaxy Pro Line - Horizon Player Ragdoll Physics

A Horizon implementation of player ragdoll physics.

## How do I use it?

You may not be able to install it the usual way into Horizon Mods. You may need to put it into the `horizon-native-mods` folder inside your Horizon installation directory, and do the build yourself.

## Commands

| Command | Effect |
| --- | --- |
| /galaxyproline ragdoll | Spawns your own ragdoll (including armor and the held items in both hands) |
| /galaxyproline ragdoll info | Prints every ragdoll that currently exists, along with their armor and held items |
| /galaxyproline ragdoll policy [allow/deny] | Allow/deny the right-click interaction policy (right-click to drag the ragdoll, enabled by default) |
| /galaxyproline ragdoll grab | Direct interaction |
| /galaxyproline ragdoll delete <id> | Deletes one (specified) ragdoll |
| /galaxyproline ragdoll clear | Deletes all ragdolls |

This mod may not be perfect, unexpected bugs may show up, but we have no better option — we need to wait for Horizon to open up more interfaces.
