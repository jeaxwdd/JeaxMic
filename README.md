<div align="center">

<img src="docs/media/icon.png" width="96" alt="">

# JeaxMic

**A clean microphone, voice effects and a soundboard for Discord, OBS and every other app and  just 40MB RAM.**

Everything runs on your own PC. No account, no cloud.

[**Download for Windows**](https://github.com/jeaxwdd/JeaxMic/releases/latest/download/JeaxMic-Setup.exe) · [Website](https://jeaxtech.org/apps/jeaxmic) · [User guide](docs/guide.md) · [What's new](docs/releases/v1.0.5.md)

![JeaxMic running: live levels, the soundboard, a recording and speech to text](docs/media/demo.gif)

[Watch in full quality (MP4)](https://github.com/jeaxwdd/JeaxMic/raw/main/docs/media/demo.mp4)

</div>

## What it does

- **Removes noise.** Keyboards, fans, traffic and room noise go; your voice stays. It keeps working while a game fills the processor.
- **Changes your voice.** Deep, helium and robot voices with filters and room sound, plus optional AI voices.
- **Plays sounds into the call.** Every sound has its own key and volume. You set separately what others hear and what you hear.
- **Shows up as JeaxMic.** Discord and other apps list the microphone under its own name.
- **Records and trims.** Save as WAV, or turn a take into a new sound.
- **Types what you say.** Speech to text runs on your PC and works in any window. It is optional and uses a lot of RAM while it works: over 1 GB with the largest model.
- **Speaks ten languages.** English, Türkçe, Deutsch, Español, Français, Português, Italiano, Polski, Nederlands, Русский.
- **Updates itself.** An **Update** button appears when a new version is out. One press installs it, and every update must carry a valid signature.

## Get started

1. Download and run [JeaxMic-Setup.exe](https://github.com/jeaxwdd/JeaxMic/releases/latest/download/JeaxMic-Setup.exe). It asks for your language first. The file is not code-signed, so SmartScreen may appear: choose **More info → Run anyway**.
2. If your PC does not have [VB-CABLE](https://www.vb-cable.com), the setup installs it too. Choose **Yes** when Windows asks, then restart the PC. VB-CABLE is VB-Audio's virtual microphone driver, which carries the sound to other apps. It is donationware, all participations are welcome.
3. Open JeaxMic, choose your microphone and press **Start**.
4. In Discord, choose **JeaxMic** as the input device. Turn off **Noise Suppression (Krisp)** and **Automatic Gain Control**, because cleaning a voice twice makes it sound robotic.

Needs Windows 10 or 11, 64-bit. Linux users can [build it from source](CONTRIBUTING.md).

## Screenshots

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/screenshots/v1.0.0/voice-light.png">
  <img src="docs/screenshots/v1.0.0/voice-dark.png" alt="Voice page: live sound waves, six dials for level and noise, the device list and voice effects">
</picture>

| Soundboard | Record |
| --- | --- |
| ![Sound pads, each with a key and a volume](docs/screenshots/v1.0.0/soundboard.png) | ![A recorded wave with trim and save controls](docs/screenshots/v1.0.0/record.png) |
| **Speech to text** | **Settings** |
| ![Dictated text and its shortcut](docs/screenshots/v1.0.0/dictation.png) | ![Shortcuts and startup options](docs/screenshots/v1.0.0/settings.png) |

## License

You may use JeaxMic for free, also in paid streams and videos. The code is here so you can read it. Copying, redistributing, selling or rebranding JeaxMic or its code is not allowed without written permission; see the [JeaxMic License](LICENSE). Parts made by others keep their own licenses, listed in [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).

---

Made by **jeaxwd** · [jeaxtech.org](https://jeaxtech.org) · [GitHub](https://github.com/jeaxwdd) · [Instagram](https://www.instagram.com/jeaxwd)
