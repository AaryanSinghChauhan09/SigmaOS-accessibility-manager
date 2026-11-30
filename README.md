# SigmaOS-accessibility-manager

Desktop accessibility features for SigmaOS.

## Features

- **Accessibility Features**: Screen reader, magnifier, high contrast, text-to-speech, keyboard navigation, voice control, braille display
- **Feature Management**: Add, remove, enable, disable features
- **Configuration**: Per-feature configuration key-value pairs
- **JSON Persistence**: `$XDG_STATE_HOME/sigmaos/accessibility-manager.json`

## CLI

```
sigmaos-accessibility-manager add <id> <name> <kind>
sigmaos-accessibility-manager remove <id>
sigmaos-accessibility-manager enable <id>
sigmaos-accessibility-manager disable <id>
sigmaos-accessibility-manager list
sigmaos-accessibility-manager set-config <id> <key> <value>
sigmaos-accessibility-manager path
```

## See Also

- [SigmaOS-screen-reader](https://github.com/AaryanSinghChauhan09/SigmaOS-screen-reader)
- [SigmaOS-voice-control](https://github.com/AaryanSinghChauhan09/SigmaOS-voice-control)
- [SigmaOS-braille](https://github.com/AaryanSinghChauhan09/SigmaOS-braille)
