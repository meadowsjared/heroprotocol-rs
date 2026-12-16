export const HEADER: "header";
export const DETAILS: "replay.details";
export const INITDATA: "replay.initdata";
export const GAME_EVENTS: "replay.game.events";
export const MESSAGE_EVENTS: "replay.message.events";
export const TRACKER_EVENTS: "replay.tracker.events";
export const ATTRIBUTES_EVENTS: "replay.attributes.events";
export const FILES: readonly [
  typeof HEADER,
  typeof DETAILS,
  typeof INITDATA,
  typeof GAME_EVENTS,
  typeof MESSAGE_EVENTS,
  typeof TRACKER_EVENTS,
  typeof ATTRIBUTES_EVENTS,
];

export type ReplayPart =
  | typeof HEADER
  | typeof DETAILS
  | typeof INITDATA
  | typeof GAME_EVENTS
  | typeof MESSAGE_EVENTS
  | typeof TRACKER_EVENTS
  | typeof ATTRIBUTES_EVENTS;

export interface OpenOptions {
  allowUnknownBuild?: boolean;
}

export interface GetOptions {
  events?: string[];
  eventIds?: number[];
  allowUnknownBuild?: boolean;
}

export interface PartRequest {
  part: string;
  options?: GetOptions;
}

export interface ReplayVersion {
  m_flags: number;
  m_major: number;
  m_minor: number;
  m_revision: number;
  m_build: number;
  m_baseBuild: number;
}

export interface ReplayHeader {
  m_signature: string;
  m_version: ReplayVersion;
  m_type: number;
  m_elapsedGameLoops: number;
  m_useScaledTime: boolean;
  m_ngdpRootKey: { m_data: string | null };
  m_dataBuildNum: number;
  m_replayCompatibilityHash?: { m_data: string | null };
  [key: string]: unknown;
}

export interface PlayerToon {
  m_region: number;
  m_programId: string;
  m_realm: number;
  m_name?: string;
  m_id: number;
}

export interface PlayerColor {
  m_a: number;
  m_r: number;
  m_g: number;
  m_b: number;
}

export interface ReplayPlayerDetails {
  m_name: string;
  m_toon: PlayerToon;
  m_race: string;
  m_color: PlayerColor;
  m_control: number;
  m_teamId: number;
  m_handicap: number;
  m_observe: number;
  m_result: number;
  m_workingSetSlotId: number | null;
  m_hero: string;
}

export interface ReplayDetails {
  m_playerList: ReplayPlayerDetails[] | null;
  m_title: string;
  m_difficulty: string;
  m_thumbnail: { m_file: string };
  m_isBlizzardMap: boolean;
  m_timeUTC: number;
  m_timeLocalOffset: number;
  m_description?: string;
  m_imageFilePath?: string;
  m_campaignIndex?: number;
  m_mapFileName: string;
  m_cacheHandles: string[] | null;
  m_miniSave: boolean;
  m_gameSpeed: number;
  m_defaultDifficulty: number;
  m_modPaths: string[] | null;
  m_restartAsTransitionMap: boolean | null;
  [key: string]: unknown;
}

export interface ReplayInitData {
  m_syncLobbyState: {
    m_userInitialData: Array<{
      m_name: string;
      m_clanTag: string | null;
      m_clanLogo: string | null;
      m_highestLeague: number | null;
      m_combinedRaceLevels: number | null;
      m_randomSeed: number;
      m_observe: number;
      m_hero: string;
      m_skin: string;
      m_mount: string;
      m_toonHandle: string;
      [key: string]: unknown;
    }>;
    m_gameDescription: {
      m_randomValue: number;
      m_gameCacheName: string;
      m_gameOptions: {
        m_amm: boolean;
        m_ammId?: number | null;
        m_competitive: boolean;
        [key: string]: unknown;
      };
      m_gameSpeed: number;
      m_gameType: number;
      m_maxUsers: number;
      m_maxObservers: number;
      m_maxPlayers: number;
      m_maxTeams: number;
      m_mapFileName: string;
      [key: string]: unknown;
    };
    m_lobbyState: {
      m_phase: number;
      m_maxUsers: number;
      m_maxObservers: number;
      m_slots: Array<{
        m_control: number;
        m_userId: number | null;
        m_teamId: number;
        m_observe: number;
        m_hero: string;
        m_skin: string;
        m_mount: string;
        m_workingSetSlotId: number | null;
        m_toonHandle: string;
        m_licenses: number[];
        [key: string]: unknown;
      }>;
      m_randomSeed: number;
      m_hostUserId: number | null;
      m_isSinglePlayer: boolean;
      m_gameDuration: number;
      [key: string]: unknown;
    };
  };
  [key: string]: unknown;
}

export interface BaseEvent {
  _event: string;
  _eventid: number;
  _gameloop: number;
  _bits: number;
}

export interface GameEvent extends BaseEvent {
  _userid: { m_userId: number };
  [key: string]: unknown;
}

export interface MessageEvent extends BaseEvent {
  _userid: { m_userId: number };
  [key: string]: unknown;
}

export interface TrackerEvent extends BaseEvent {
  [key: string]: unknown;
}

export interface AttributeEntry {
  namespace: number;
  attrid: number;
  value: string;
}

export interface ReplayAttributesEvents {
  source?: number;
  mapNameSpace?: number;
  scopes?: Record<string, Record<string, AttributeEntry[]>>;
}

export class ReplayArchive {
  private constructor();
  static open(path: string, options?: OpenOptions): ReplayArchive;
  static fromBuffer(buffer: Buffer, options?: OpenOptions): ReplayArchive;
  readonly baseBuild: number;
  header(): ReplayHeader;
  get(part: typeof HEADER, options?: GetOptions): ReplayHeader;
  get(part: typeof DETAILS, options?: GetOptions): ReplayDetails;
  get(part: typeof INITDATA, options?: GetOptions): ReplayInitData;
  get(part: typeof GAME_EVENTS, options?: GetOptions): GameEvent[];
  get(part: typeof MESSAGE_EVENTS, options?: GetOptions): MessageEvent[];
  get(part: typeof TRACKER_EVENTS, options?: GetOptions): TrackerEvent[];
  get(part: typeof ATTRIBUTES_EVENTS, options?: GetOptions): ReplayAttributesEvents;
  get(part: string, options?: GetOptions): unknown;
  getMany(requests: PartRequest[]): Record<string, unknown>;
  readRaw(filename: string): Buffer;
}

export function open(path: string, options?: OpenOptions): ReplayArchive;
export function get(part: typeof HEADER, file: string | ReplayArchive, options?: GetOptions): ReplayHeader;
export function get(part: typeof DETAILS, file: string | ReplayArchive, options?: GetOptions): ReplayDetails;
export function get(part: typeof INITDATA, file: string | ReplayArchive, options?: GetOptions): ReplayInitData;
export function get(part: typeof GAME_EVENTS, file: string | ReplayArchive, options?: GetOptions): GameEvent[];
export function get(part: typeof MESSAGE_EVENTS, file: string | ReplayArchive, options?: GetOptions): MessageEvent[];
export function get(part: typeof TRACKER_EVENTS, file: string | ReplayArchive, options?: GetOptions): TrackerEvent[];
export function get(part: typeof ATTRIBUTES_EVENTS, file: string | ReplayArchive, options?: GetOptions): ReplayAttributesEvents;
export function get(part: string, file: string | ReplayArchive, options?: GetOptions): Buffer | undefined;
export function getMany(requests: PartRequest[], file: string | ReplayArchive, options?: OpenOptions): Record<string, unknown>;
