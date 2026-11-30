import { invoke } from "@tauri-apps/api/core";
import type { LibrarySnapshot } from "./library.ts";

export function getLibrary(): Promise<LibrarySnapshot> {
  return invoke<LibrarySnapshot>("get_library");
}
