import { invoke } from "@tauri-apps/api/core";
import type { LibrarySnapshot } from "./library.ts";
import type { LibraryChange, NativeSnapshot, ProfileStatus } from "./profile.ts";

export function getLibrary(): Promise<LibrarySnapshot> {
  return invoke<LibrarySnapshot>("get_library");
}

export function getProfile(): Promise<ProfileStatus> {
  return invoke<ProfileStatus>("get_profile");
}

export function importProfile(chooseSource: boolean): Promise<NativeSnapshot | null> {
  return invoke<NativeSnapshot | null>("import_profile", { chooseSource });
}

export function changeLibrary(revision: string, change: LibraryChange): Promise<NativeSnapshot | null> {
  return invoke<NativeSnapshot | null>("change_library", { revision, change });
}
