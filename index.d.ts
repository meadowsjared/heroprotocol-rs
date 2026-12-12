export const HEADER: "header";
export const DETAILS: "replay.details";
export const INITDATA: "replay.initdata";
export const GAME_EVENTS: "replay.game.events";
export const MESSAGE_EVENTS: "replay.message.events";
export const TRACKER_EVENTS: "replay.tracker.events";
export const ATTRIBUTES_EVENTS: "replay.attributes.events";
export const FILES: string[];

export class ReplayArchive {
  private constructor();
  static open(path: string): ReplayArchive;
  static fromBuffer(buffer: Buffer): ReplayArchive;
  readonly baseBuild: number;
  header(): Record<string, unknown>;
  get(part: string): unknown;
  readRaw(filename: string): Buffer;
}

export function open(path: string): ReplayArchive;
export function get(part: string, path: string): unknown;
