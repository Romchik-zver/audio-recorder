
# Audio Recorder

A simple Rust audio recorder for recording audio from the default device.

IMPORTANT: If you set the default to Stereo Mix(Windows), BlackHole(MacOS), or PulseAudio(Linux), the audio recording will be directly from the device itself(recording audio from conversations, calls, videos, streams, etc.).

| Перевод/Translate
v

Простой аудио-рекордер на Rust для записи звука с устройства по умолчанию.

ВАЖНО: если поставить по умолчанию Stereo Mix(Windows), BlackHole(MacOS), PulseAudio(Linux), то запись звука будет непосредственно с самого устройства(запись звука разговоров, созвонов, видео, стримов и т.д.)

## Special

- Recording from the default microphone
- Auto-creation of the `recordings` folder where you cloned my repository
- Timed file names
- WAV format

| Перевод/Translate
v

- Запись с микрофона по умолчанию
- Авто-создание папки `recordings` там, где вы клонировали мой репозиторий
- Имена файлов с временными метками
- Формат WAV

## Installation/Установка
```bash
git clone https://github.com/твой-username/audio-recorder.git
cd audio-recorder
cargo run
```

**Recommendation** Installing CMake on your device, as the program may not work properly without it

| Перевод/Translate
v

**Советую** Установите CMake на ваше устройство, без него программа может работать некорректно