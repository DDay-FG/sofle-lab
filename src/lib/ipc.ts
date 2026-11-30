import { invoke } from "@tauri-apps/api/core";

export interface KeyBinding {
  index: number;
  behavior: string;
  params: string[];
  text: string;
  spanStart: number;
  spanEnd: number;
}

export interface Layer {
  id: number;
  name: string;
  displayName: string;
  bindings: KeyBinding[];
}

export interface HazardInfo {
  start: number;
  end: number;
  excerpt: string;
}

export interface EncoderBinding {
  label: string;
  cw: string;
  ccw: string;
}

export interface KeymapModel {
  layers: Layer[];
  encoders: EncoderBinding[];
  hazards: HazardInfo[];
  fileSha256: string;
}

export interface BindingEditIn {
  layerId: number;
  index: number;
  newText: string;
}

export interface EncoderEditIn {
  label: string;
  cw: string;
  ccw: string;
}

export function applyEdits(
  bindingEdits: BindingEditIn[],
  encoderEdits: EncoderEditIn[],
  expectedSha256: string,
): Promise<KeymapModel> {
  return invoke<KeymapModel>("apply_edits", { bindingEdits, encoderEdits, expectedSha256 });
}

export interface RepoConfig {
  repoPath: string;
  keymapPath: string;
  isSample: boolean;
  envOverride: boolean;
}

export const getRepoConfig = () => invoke<RepoConfig>("get_repo_config");
export const setRepoPath = (repoPath: string) => invoke<RepoConfig>("set_repo_path", { repoPath });
export const useSampleRepo = () => invoke<RepoConfig>("use_sample_repo");

export function loadKeymap(repoPath?: string): Promise<KeymapModel> {
  return invoke<KeymapModel>("load_keymap", { repoPath });
}

export interface FileStatus {
  path: string;
  state: string;
}

export function gitStatus(): Promise<FileStatus[]> {
  return invoke<FileStatus[]>("git_status");
}

export function gitDiff(): Promise<string> {
  return invoke<string>("git_diff");
}

export function gitCommit(paths: string[], message: string): Promise<string> {
  return invoke<string>("git_commit", { paths, message });
}

export function gitPush(): Promise<string> {
  return invoke<string>("git_push");
}

export interface Target {
  board: string;
  shield: string;
  snippet: string | null;
  cmakeArgs: string[];
  artifactName: string;
}

export interface DockerStatus {
  installed: boolean;
  daemonRunning: boolean;
}

export interface ArtifactInfo {
  name: string;
  path: string;
}

export interface BuildDone {
  ok: boolean;
  artifact: string | null;
  error: string | null;
}

export const dockerStatus = () => invoke<DockerStatus>("docker_status");
export const startDocker = () => invoke<void>("start_docker");
export const listTargets = () => invoke<Target[]>("list_targets");
export const runBuild = (artifactName: string) => invoke<void>("run_build", { artifactName });
export const listArtifacts = () => invoke<ArtifactInfo[]>("list_artifacts");
export const bootloaderVolume = () => invoke<string | null>("bootloader_volume");
export const flashArtifact = (path: string) => invoke<void>("flash_artifact", { path });

export interface UsbStatus {
  sofleConnected: boolean;
  product: string | null;
  serialPorts: string[];
}

export const usbStatus = () => invoke<UsbStatus>("usb_status");

export interface CounterStatus {
  installed: boolean;
  state: string;
  heartbeatFresh: boolean;
  dayCount: number;
}

export const counterStatus = () => invoke<CounterStatus>("counter_status");
export const counterInstall = () => invoke<void>("counter_install");
export const counterUninstall = () => invoke<void>("counter_uninstall");
export const openInputMonitoring = () => invoke<void>("open_input_monitoring");

export function saveBinding(
  layerId: number,
  index: number,
  newText: string,
  expectedSha256: string,
): Promise<KeymapModel> {
  return invoke<KeymapModel>("save_binding", { layerId, index, newText, expectedSha256 });
}
