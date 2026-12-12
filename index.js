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
  get: native.get,
};
