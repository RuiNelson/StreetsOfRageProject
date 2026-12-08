import { platformInfo } from "@/lib/tauri";

// Jingles for the end of the long steps (extract sound, build); the files live in `public/`.
// Never on Linux (user decision): the AppImage has no GStreamer plugins, and WebKitGTK's web
// process crashed for want of an audio sink, leaving the window blank (GitHub issue 14). The
// check comes before the `Audio` is made, since loading the file is enough to start GStreamer.
export function playResult(success: boolean) {
  platformInfo()
    .then((info) => {
      if (info.platform === "linux") return;
      const audio = new Audio(success ? "/success.mp3" : "/failure.mp3");
      return audio.play();
    })
    .catch(() => {});
}
