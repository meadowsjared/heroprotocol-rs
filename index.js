"use strict";

const path = require("path");
const native = require(path.join(__dirname, "heroprotocol.node"));

const HEADER = "header";
const DETAILS = "replay.details";
const INITDATA = "replay.initdata";
const GAME_EVENTS = "replay.game.events";
const MESSAGE_EVENTS = "replay.message.events";
const TRACKER_EVENTS = "replay.tracker.events";
const ATTRIBUTES_EVENTS = "replay.attributes.events";
const FILES = [
  HEADER,
  DETAILS,
  INITDATA,
  GAME_EVENTS,
  MESSAGE_EVENTS,
  TRACKER_EVENTS,
  ATTRIBUTES_EVENTS,
];
const PARSED_PARTS = new Set(FILES);

let cachedPath = null;
let cachedAllowUnknown = false;
let cachedArchive = null;

function openCached(file, options) {
  const resolved = path.resolve(file);
  const allowUnknownBuild = Boolean(options && options.allowUnknownBuild);
  if (cachedArchive && cachedPath === resolved && cachedAllowUnknown === allowUnknownBuild) {
    return cachedArchive;
  }
  const archive = native.open(resolved, allowUnknownBuild ? { allowUnknownBuild: true } : undefined);
  cachedPath = resolved;
  cachedAllowUnknown = allowUnknownBuild;
  cachedArchive = archive;
  return archive;
}

function get(part, file, options) {
  const archive = typeof file === "string" ? openCached(file, options) : file;
  if (PARSED_PARTS.has(part)) {
    return archive.get(part, options);
  }
  try {
    return archive.readRaw(part);
  } catch (err) {
    if (err && typeof err.message === "string" && err.message.startsWith("file not found")) {
      return undefined;
    }
    throw err;
  }
}

function getMany(requests, file, options) {
  const archive = typeof file === "string" ? openCached(file, options) : file;
  return archive.getMany(requests);
}

module.exports = {
  HEADER,
  DETAILS,
  INITDATA,
  GAME_EVENTS,
  MESSAGE_EVENTS,
  TRACKER_EVENTS,
  ATTRIBUTES_EVENTS,
  FILES,
  ReplayArchive: native.ReplayArchive,
  open: native.open,
  get,
  getMany,
};
