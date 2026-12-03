![alt](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/logo.png?raw=true)

🇨🇳 [中文](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/README.md)
🇺🇸 [English](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/README.en.md)
🇷🇺 [Русский язык](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/README.ru.md)
🇯🇵 [日本語](https://github.com/zrwlUP/Galaxy_Pro_Line-Horizon_PlayerDoll_Physics/blob/main/README.ja.md)

# Galaxy Pro Line, никогда не заканчивается!

Кстати, GitHub-репозиторий Horizon исчез, так что в последнее время я, возможно, не буду поддерживать этот проект.

>⚠️В том числе сгенерированный ИИ код, но это никак не связано с физикой тряпичных кукол из Fabric-версии «Galaxy Pro Line — Убийство, которое не заканчивается» — это было исключительно требованием интерфейсов.

Изначально в Horizon не было физики тряпичных кукол, но я всё же постарался её реализовать — пробелов в интерфейсах было слишком много, а документация по разработке была из тех, которые большинству людей просто невозможно прочитать.

Horizon я, честно говоря, так и не понял, поэтому мне пришлось привлечь ИИ к совместной разработке.

Для Fabric-версии я на самом деле не стал выдавать лицензию (ARR), но учитывая ужасное окружение самого Horizon, эта версия публикуется открыто (Apache 2.0), и я надеюсь, что ты сможешь продолжить работу с ней, если захочешь.

---

# Galaxy Pro Line — физика тряпичных кукол игроков в Horizon

Реализация физики тряпичных кукол игроков для Horizon.

## Как пользоваться?

Скорее всего, ты не сможешь установить это обычным способом через Horizon Mods. Возможно, тебе придётся положить файл в папку `horizon-native-mods` внутри каталога установки Horizon и выполнить сборку самостоятельно.

## Команды

| Команда | Эффект |
| --- | --- |
| /galaxyproline ragdoll | Создаёт твою собственную тряпичную куклу (включая броню и предметы в руках) |
| /galaxyproline ragdoll info | Выводит список всех существующих тряпичных кукол, а также их броню и предметы в руках |
| /galaxyproline ragdoll policy [allow/deny] | Разрешить/запретить взаимодействие правой кнопкой мыши (перетаскивание куклы правой кнопкой, включено по умолчанию) |
| /galaxyproline ragdoll grab | Прямое взаимодействие |
| /galaxyproline ragdoll delete <id> | Удаляет одну (указанную) тряпичную куклу |
| /galaxyproline ragdoll clear | Удаляет все тряпичные куклы |

Этот мод может быть не идеальным, могут возникать неожиданные баги, но лучшего варианта у нас нет — нам приходится ждать, пока Horizon откроет больше интерфейсов.
