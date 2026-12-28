import {check} from "@tauri-apps/plugin-updater";
import {relaunch} from "@tauri-apps/plugin-process";

export function hasUpdate() {
    return check();
}

export async function installUpdate(update: NonNullable<Awaited<ReturnType<typeof check>>>) {
    await update.downloadAndInstall();
}

export async function relaunchUpdate() {
    await relaunch();
}