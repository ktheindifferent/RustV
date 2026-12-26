# Shared test inputs

The Arduino sources cover arrays, choices, clock access and persistent
state. [EEPROM rotation](arduino_settings.rv) writes seven generations to
the last three slots of a disposable emulator device. [source-card.png](source-card.png) is a known image for SDK
checks. The compressed Gitbox index exercises compatibility with an
earlier stored format. Keep these inputs stable when changing readers.
See [the test index](../README.md) to locate their consumers.
