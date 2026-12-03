![alt](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/logo.png?raw=true)

🇨🇳 [中文](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/README.md) 
🇺🇸 [English](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/README.en.md) 
🇷🇺 [Русский язык](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/README.ru.md)
🇯🇵 [日本語](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/README.ja.md)

# 银河专线,永不落幕!

顺便提一嘴，Horizon的Github仓库没了，所以最近可能不再考虑维护这个项目

>⚠️包括AI生成代码，但这跟Fabric版本《银河专线-永不终结的谋杀》的布娃娃物理无关，这完全是接口需要

Horizon原本是没有布娃娃物理的，但我已经尽量做到了实现，那个是不是因为面对的是缺少了特别多的缺口，以及人都可能不太读得懂的开发文档

由于Horizon我确实看不太懂，所以我不得不借助AI一起完成这些开发工作

Fabric版本实际上我并没有选择给予许可（ARR），不过考虑到Horizon本身糟糕的环境，所以这个是公开的（Apache 2.0），也希望你能拿着这个继续往前推，只要你愿意

---

# 银河专线-Horizon玩家布娃娃物理

完成Horizon对玩家布娃娃物理的实现

## 如何使用？

你可能无法按照常规安装到Horizon Mod中，你可能需要在Horizon安装目录中的horizon-native-mods中，并且需要自行执行构建

## 指令

| 命令 | 效果 |
| --- | --- |
| /galaxyproline ragdoll | 生成你自己的布娃娃（包括盔甲和双手的手持物） |
| /galaxyproline ragdoll info | 打印所有存在的布娃娃和布娃娃的盔甲和手持物 |
| /galaxyproline ragdoll policy [allow/deny] | 允许/禁止右键交互策略（使用右键拖动布娃娃，默认开启） |
| /galaxyproline ragdoll grab | 直接交互 |
| /galaxyproline ragdoll delete <id> | 删除一个（指定）布娃娃 |
| /galaxyproline ragdoll clear | 删除所有布娃娃 |

这个模组可能不太完美，会出现意料之外的Bug，但我们没有更好的办法了，我们需要等待Horizon给予更多的接口