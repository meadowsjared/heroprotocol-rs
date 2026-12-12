use crate::decoders::{ChoiceField, StructField, TypeInfo};
use crate::protocol::{EventType, Protocol};

const TYPEINFOS: &[TypeInfo] = &[
    TypeInfo::Int { min: 0, bits: 7 }, // 0
    TypeInfo::Int { min: 0, bits: 4 }, // 1
    TypeInfo::Int { min: 0, bits: 5 }, // 2
    TypeInfo::Int { min: 0, bits: 6 }, // 3
    TypeInfo::Int { min: 0, bits: 14 }, // 4
    TypeInfo::Int { min: 0, bits: 22 }, // 5
    TypeInfo::Int { min: 0, bits: 32 }, // 6
    TypeInfo::Choice { min: 0, bits: 2, fields: &[ChoiceField { tag: 0, name: "m_uint6", type_id: 3 }, ChoiceField { tag: 1, name: "m_uint14", type_id: 4 }, ChoiceField { tag: 2, name: "m_uint22", type_id: 5 }, ChoiceField { tag: 3, name: "m_uint32", type_id: 6 }] }, // 7
    TypeInfo::Struct { fields: &[StructField { name: "m_userId", type_id: 2, tag: -1 }] }, // 8
    TypeInfo::Blob { min: 0, bits: 8 }, // 9
    TypeInfo::Int { min: 0, bits: 8 }, // 10
    TypeInfo::Struct { fields: &[StructField { name: "m_flags", type_id: 10, tag: 0 }, StructField { name: "m_major", type_id: 10, tag: 1 }, StructField { name: "m_minor", type_id: 10, tag: 2 }, StructField { name: "m_revision", type_id: 10, tag: 3 }, StructField { name: "m_build", type_id: 6, tag: 4 }, StructField { name: "m_baseBuild", type_id: 6, tag: 5 }] }, // 11
    TypeInfo::Int { min: 0, bits: 3 }, // 12
    TypeInfo::Bool, // 13
    TypeInfo::Array { min: 16, bits: 0, type_id: 10 }, // 14
    TypeInfo::Optional { type_id: 14 }, // 15
    TypeInfo::Blob { min: 16, bits: 0 }, // 16
    TypeInfo::Struct { fields: &[StructField { name: "m_dataDeprecated", type_id: 15, tag: 0 }, StructField { name: "m_data", type_id: 16, tag: 1 }] }, // 17
    TypeInfo::Struct { fields: &[StructField { name: "m_signature", type_id: 9, tag: 0 }, StructField { name: "m_version", type_id: 11, tag: 1 }, StructField { name: "m_type", type_id: 12, tag: 2 }, StructField { name: "m_elapsedGameLoops", type_id: 6, tag: 3 }, StructField { name: "m_useScaledTime", type_id: 13, tag: 4 }, StructField { name: "m_ngdpRootKey", type_id: 17, tag: 5 }, StructField { name: "m_dataBuildNum", type_id: 6, tag: 6 }, StructField { name: "m_fixedFileHash", type_id: 17, tag: 7 }] }, // 18
    TypeInfo::Fourcc, // 19
    TypeInfo::Blob { min: 0, bits: 7 }, // 20
    TypeInfo::Int { min: 0, bits: 64 }, // 21
    TypeInfo::Struct { fields: &[StructField { name: "m_region", type_id: 10, tag: 0 }, StructField { name: "m_programId", type_id: 19, tag: 1 }, StructField { name: "m_realm", type_id: 6, tag: 2 }, StructField { name: "m_name", type_id: 20, tag: 3 }, StructField { name: "m_id", type_id: 21, tag: 4 }] }, // 22
    TypeInfo::Struct { fields: &[StructField { name: "m_a", type_id: 10, tag: 0 }, StructField { name: "m_r", type_id: 10, tag: 1 }, StructField { name: "m_g", type_id: 10, tag: 2 }, StructField { name: "m_b", type_id: 10, tag: 3 }] }, // 23
    TypeInfo::Int { min: 0, bits: 2 }, // 24
    TypeInfo::Optional { type_id: 10 }, // 25
    TypeInfo::Struct { fields: &[StructField { name: "m_name", type_id: 9, tag: 0 }, StructField { name: "m_toon", type_id: 22, tag: 1 }, StructField { name: "m_race", type_id: 9, tag: 2 }, StructField { name: "m_color", type_id: 23, tag: 3 }, StructField { name: "m_control", type_id: 10, tag: 4 }, StructField { name: "m_teamId", type_id: 1, tag: 5 }, StructField { name: "m_handicap", type_id: 0, tag: 6 }, StructField { name: "m_observe", type_id: 24, tag: 7 }, StructField { name: "m_result", type_id: 24, tag: 8 }, StructField { name: "m_workingSetSlotId", type_id: 25, tag: 9 }, StructField { name: "m_hero", type_id: 9, tag: 10 }] }, // 26
    TypeInfo::Array { min: 0, bits: 5, type_id: 26 }, // 27
    TypeInfo::Optional { type_id: 27 }, // 28
    TypeInfo::Blob { min: 0, bits: 10 }, // 29
    TypeInfo::Blob { min: 0, bits: 11 }, // 30
    TypeInfo::Struct { fields: &[StructField { name: "m_file", type_id: 30, tag: 0 }] }, // 31
    TypeInfo::Optional { type_id: 13 }, // 32
    TypeInfo::Int { min: -9223372036854776000, bits: 64 }, // 33
    TypeInfo::Blob { min: 0, bits: 12 }, // 34
    TypeInfo::Blob { min: 40, bits: 0 }, // 35
    TypeInfo::Array { min: 0, bits: 6, type_id: 35 }, // 36
    TypeInfo::Optional { type_id: 36 }, // 37
    TypeInfo::Array { min: 0, bits: 6, type_id: 30 }, // 38
    TypeInfo::Optional { type_id: 38 }, // 39
    TypeInfo::Struct { fields: &[StructField { name: "m_playerList", type_id: 28, tag: 0 }, StructField { name: "m_title", type_id: 29, tag: 1 }, StructField { name: "m_difficulty", type_id: 9, tag: 2 }, StructField { name: "m_thumbnail", type_id: 31, tag: 3 }, StructField { name: "m_isBlizzardMap", type_id: 13, tag: 4 }, StructField { name: "m_restartAsTransitionMap", type_id: 32, tag: 16 }, StructField { name: "m_timeUTC", type_id: 33, tag: 5 }, StructField { name: "m_timeLocalOffset", type_id: 33, tag: 6 }, StructField { name: "m_description", type_id: 34, tag: 7 }, StructField { name: "m_imageFilePath", type_id: 30, tag: 8 }, StructField { name: "m_campaignIndex", type_id: 10, tag: 15 }, StructField { name: "m_mapFileName", type_id: 30, tag: 9 }, StructField { name: "m_cacheHandles", type_id: 37, tag: 10 }, StructField { name: "m_miniSave", type_id: 13, tag: 11 }, StructField { name: "m_gameSpeed", type_id: 12, tag: 12 }, StructField { name: "m_defaultDifficulty", type_id: 3, tag: 13 }, StructField { name: "m_modPaths", type_id: 39, tag: 14 }] }, // 40
    TypeInfo::Optional { type_id: 9 }, // 41
    TypeInfo::Optional { type_id: 35 }, // 42
    TypeInfo::Optional { type_id: 6 }, // 43
    TypeInfo::Struct { fields: &[StructField { name: "m_race", type_id: 25, tag: -1 }] }, // 44
    TypeInfo::Struct { fields: &[StructField { name: "m_team", type_id: 25, tag: -1 }] }, // 45
    TypeInfo::Blob { min: 0, bits: 9 }, // 46
    TypeInfo::Struct { fields: &[StructField { name: "m_name", type_id: 9, tag: -18 }, StructField { name: "m_clanTag", type_id: 41, tag: -17 }, StructField { name: "m_clanLogo", type_id: 42, tag: -16 }, StructField { name: "m_highestLeague", type_id: 25, tag: -15 }, StructField { name: "m_combinedRaceLevels", type_id: 43, tag: -14 }, StructField { name: "m_randomSeed", type_id: 6, tag: -13 }, StructField { name: "m_racePreference", type_id: 44, tag: -12 }, StructField { name: "m_teamPreference", type_id: 45, tag: -11 }, StructField { name: "m_testMap", type_id: 13, tag: -10 }, StructField { name: "m_testAuto", type_id: 13, tag: -9 }, StructField { name: "m_examine", type_id: 13, tag: -8 }, StructField { name: "m_customInterface", type_id: 13, tag: -7 }, StructField { name: "m_testType", type_id: 6, tag: -6 }, StructField { name: "m_observe", type_id: 24, tag: -5 }, StructField { name: "m_hero", type_id: 46, tag: -4 }, StructField { name: "m_skin", type_id: 46, tag: -3 }, StructField { name: "m_mount", type_id: 46, tag: -2 }, StructField { name: "m_toonHandle", type_id: 20, tag: -1 }] }, // 47
    TypeInfo::Array { min: 0, bits: 5, type_id: 47 }, // 48
    TypeInfo::Struct { fields: &[StructField { name: "m_lockTeams", type_id: 13, tag: -15 }, StructField { name: "m_teamsTogether", type_id: 13, tag: -14 }, StructField { name: "m_advancedSharedControl", type_id: 13, tag: -13 }, StructField { name: "m_randomRaces", type_id: 13, tag: -12 }, StructField { name: "m_battleNet", type_id: 13, tag: -11 }, StructField { name: "m_amm", type_id: 13, tag: -10 }, StructField { name: "m_competitive", type_id: 13, tag: -9 }, StructField { name: "m_practice", type_id: 13, tag: -8 }, StructField { name: "m_cooperative", type_id: 13, tag: -7 }, StructField { name: "m_noVictoryOrDefeat", type_id: 13, tag: -6 }, StructField { name: "m_heroDuplicatesAllowed", type_id: 13, tag: -5 }, StructField { name: "m_fog", type_id: 24, tag: -4 }, StructField { name: "m_observers", type_id: 24, tag: -3 }, StructField { name: "m_userDifficulty", type_id: 24, tag: -2 }, StructField { name: "m_clientDebugFlags", type_id: 21, tag: -1 }] }, // 49
    TypeInfo::Int { min: 1, bits: 4 }, // 50
    TypeInfo::Int { min: 1, bits: 8 }, // 51
    TypeInfo::BitArray { min: 0, bits: 6 }, // 52
    TypeInfo::BitArray { min: 0, bits: 8 }, // 53
    TypeInfo::BitArray { min: 0, bits: 2 }, // 54
    TypeInfo::BitArray { min: 0, bits: 7 }, // 55
    TypeInfo::Struct { fields: &[StructField { name: "m_allowedColors", type_id: 52, tag: -6 }, StructField { name: "m_allowedRaces", type_id: 53, tag: -5 }, StructField { name: "m_allowedDifficulty", type_id: 52, tag: -4 }, StructField { name: "m_allowedControls", type_id: 53, tag: -3 }, StructField { name: "m_allowedObserveTypes", type_id: 54, tag: -2 }, StructField { name: "m_allowedAIBuilds", type_id: 55, tag: -1 }] }, // 56
    TypeInfo::Array { min: 0, bits: 5, type_id: 56 }, // 57
    TypeInfo::Struct { fields: &[StructField { name: "m_randomValue", type_id: 6, tag: -26 }, StructField { name: "m_gameCacheName", type_id: 29, tag: -25 }, StructField { name: "m_gameOptions", type_id: 49, tag: -24 }, StructField { name: "m_gameSpeed", type_id: 12, tag: -23 }, StructField { name: "m_gameType", type_id: 12, tag: -22 }, StructField { name: "m_maxUsers", type_id: 2, tag: -21 }, StructField { name: "m_maxObservers", type_id: 2, tag: -20 }, StructField { name: "m_maxPlayers", type_id: 2, tag: -19 }, StructField { name: "m_maxTeams", type_id: 50, tag: -18 }, StructField { name: "m_maxColors", type_id: 3, tag: -17 }, StructField { name: "m_maxRaces", type_id: 51, tag: -16 }, StructField { name: "m_maxControls", type_id: 10, tag: -15 }, StructField { name: "m_mapSizeX", type_id: 10, tag: -14 }, StructField { name: "m_mapSizeY", type_id: 10, tag: -13 }, StructField { name: "m_mapFileSyncChecksum", type_id: 6, tag: -12 }, StructField { name: "m_mapFileName", type_id: 30, tag: -11 }, StructField { name: "m_mapAuthorName", type_id: 9, tag: -10 }, StructField { name: "m_modFileSyncChecksum", type_id: 6, tag: -9 }, StructField { name: "m_slotDescriptions", type_id: 57, tag: -8 }, StructField { name: "m_defaultDifficulty", type_id: 3, tag: -7 }, StructField { name: "m_defaultAIBuild", type_id: 0, tag: -6 }, StructField { name: "m_cacheHandles", type_id: 36, tag: -5 }, StructField { name: "m_hasExtensionMod", type_id: 13, tag: -4 }, StructField { name: "m_isBlizzardMap", type_id: 13, tag: -3 }, StructField { name: "m_isPremadeFFA", type_id: 13, tag: -2 }, StructField { name: "m_isCoopMode", type_id: 13, tag: -1 }] }, // 58
    TypeInfo::Optional { type_id: 1 }, // 59
    TypeInfo::Optional { type_id: 2 }, // 60
    TypeInfo::Struct { fields: &[StructField { name: "m_color", type_id: 60, tag: -1 }] }, // 61
    TypeInfo::Array { min: 0, bits: 4, type_id: 46 }, // 62
    TypeInfo::Array { min: 0, bits: 17, type_id: 6 }, // 63
    TypeInfo::Array { min: 0, bits: 9, type_id: 6 }, // 64
    TypeInfo::Struct { fields: &[StructField { name: "m_control", type_id: 10, tag: -22 }, StructField { name: "m_userId", type_id: 59, tag: -21 }, StructField { name: "m_teamId", type_id: 1, tag: -20 }, StructField { name: "m_colorPref", type_id: 61, tag: -19 }, StructField { name: "m_racePref", type_id: 44, tag: -18 }, StructField { name: "m_difficulty", type_id: 3, tag: -17 }, StructField { name: "m_aiBuild", type_id: 0, tag: -16 }, StructField { name: "m_handicap", type_id: 0, tag: -15 }, StructField { name: "m_observe", type_id: 24, tag: -14 }, StructField { name: "m_logoIndex", type_id: 6, tag: -13 }, StructField { name: "m_hero", type_id: 46, tag: -12 }, StructField { name: "m_skin", type_id: 46, tag: -11 }, StructField { name: "m_mount", type_id: 46, tag: -10 }, StructField { name: "m_artifacts", type_id: 62, tag: -9 }, StructField { name: "m_workingSetSlotId", type_id: 25, tag: -8 }, StructField { name: "m_rewards", type_id: 63, tag: -7 }, StructField { name: "m_toonHandle", type_id: 20, tag: -6 }, StructField { name: "m_licenses", type_id: 64, tag: -5 }, StructField { name: "m_tandemLeaderUserId", type_id: 59, tag: -4 }, StructField { name: "m_commander", type_id: 46, tag: -3 }, StructField { name: "m_commanderLevel", type_id: 6, tag: -2 }, StructField { name: "m_hasSilencePenalty", type_id: 13, tag: -1 }] }, // 65
    TypeInfo::Array { min: 0, bits: 5, type_id: 65 }, // 66
    TypeInfo::Struct { fields: &[StructField { name: "m_phase", type_id: 12, tag: -11 }, StructField { name: "m_maxUsers", type_id: 2, tag: -10 }, StructField { name: "m_maxObservers", type_id: 2, tag: -9 }, StructField { name: "m_slots", type_id: 66, tag: -8 }, StructField { name: "m_randomSeed", type_id: 6, tag: -7 }, StructField { name: "m_hostUserId", type_id: 59, tag: -6 }, StructField { name: "m_isSinglePlayer", type_id: 13, tag: -5 }, StructField { name: "m_pickedMapTag", type_id: 10, tag: -4 }, StructField { name: "m_gameDuration", type_id: 6, tag: -3 }, StructField { name: "m_defaultDifficulty", type_id: 3, tag: -2 }, StructField { name: "m_defaultAIBuild", type_id: 0, tag: -1 }] }, // 67
    TypeInfo::Struct { fields: &[StructField { name: "m_userInitialData", type_id: 48, tag: -3 }, StructField { name: "m_gameDescription", type_id: 58, tag: -2 }, StructField { name: "m_lobbyState", type_id: 67, tag: -1 }] }, // 68
    TypeInfo::Struct { fields: &[StructField { name: "m_syncLobbyState", type_id: 68, tag: -1 }] }, // 69
    TypeInfo::Struct { fields: &[StructField { name: "m_name", type_id: 20, tag: -1 }] }, // 70
    TypeInfo::Blob { min: 0, bits: 6 }, // 71
    TypeInfo::Struct { fields: &[StructField { name: "m_name", type_id: 71, tag: -1 }] }, // 72
    TypeInfo::Struct { fields: &[StructField { name: "m_name", type_id: 71, tag: -3 }, StructField { name: "m_type", type_id: 6, tag: -2 }, StructField { name: "m_data", type_id: 20, tag: -1 }] }, // 73
    TypeInfo::Struct { fields: &[StructField { name: "m_type", type_id: 6, tag: -3 }, StructField { name: "m_name", type_id: 71, tag: -2 }, StructField { name: "m_data", type_id: 34, tag: -1 }] }, // 74
    TypeInfo::Array { min: 0, bits: 5, type_id: 10 }, // 75
    TypeInfo::Struct { fields: &[StructField { name: "m_signature", type_id: 75, tag: -2 }, StructField { name: "m_toonHandle", type_id: 20, tag: -1 }] }, // 76
    TypeInfo::Struct { fields: &[StructField { name: "m_gameFullyDownloaded", type_id: 13, tag: -14 }, StructField { name: "m_developmentCheatsEnabled", type_id: 13, tag: -13 }, StructField { name: "m_testCheatsEnabled", type_id: 13, tag: -12 }, StructField { name: "m_multiplayerCheatsEnabled", type_id: 13, tag: -11 }, StructField { name: "m_syncChecksummingEnabled", type_id: 13, tag: -10 }, StructField { name: "m_isMapToMapTransition", type_id: 13, tag: -9 }, StructField { name: "m_debugPauseEnabled", type_id: 13, tag: -8 }, StructField { name: "m_useGalaxyAsserts", type_id: 13, tag: -7 }, StructField { name: "m_platformMac", type_id: 13, tag: -6 }, StructField { name: "m_cameraFollow", type_id: 13, tag: -5 }, StructField { name: "m_baseBuildNum", type_id: 6, tag: -4 }, StructField { name: "m_buildNum", type_id: 6, tag: -3 }, StructField { name: "m_versionFlags", type_id: 6, tag: -2 }, StructField { name: "m_hotkeyProfile", type_id: 46, tag: -1 }] }, // 77
    TypeInfo::Struct { fields: &[] }, // 78
    TypeInfo::Int { min: 0, bits: 16 }, // 79
    TypeInfo::Struct { fields: &[StructField { name: "x", type_id: 79, tag: -2 }, StructField { name: "y", type_id: 79, tag: -1 }] }, // 80
    TypeInfo::Struct { fields: &[StructField { name: "m_which", type_id: 12, tag: -2 }, StructField { name: "m_target", type_id: 80, tag: -1 }] }, // 81
    TypeInfo::Struct { fields: &[StructField { name: "m_fileName", type_id: 30, tag: -5 }, StructField { name: "m_automatic", type_id: 13, tag: -4 }, StructField { name: "m_overwrite", type_id: 13, tag: -3 }, StructField { name: "m_name", type_id: 9, tag: -2 }, StructField { name: "m_description", type_id: 29, tag: -1 }] }, // 82
    TypeInfo::Int { min: 1, bits: 32 }, // 83
    TypeInfo::Struct { fields: &[StructField { name: "m_sequence", type_id: 83, tag: -1 }] }, // 84
    TypeInfo::Null, // 85
    TypeInfo::Int { min: 0, bits: 20 }, // 86
    TypeInfo::Int { min: -2147483648, bits: 32 }, // 87
    TypeInfo::Struct { fields: &[StructField { name: "x", type_id: 86, tag: -3 }, StructField { name: "y", type_id: 86, tag: -2 }, StructField { name: "z", type_id: 87, tag: -1 }] }, // 88
    TypeInfo::Struct { fields: &[StructField { name: "m_targetUnitFlags", type_id: 79, tag: -7 }, StructField { name: "m_timer", type_id: 10, tag: -6 }, StructField { name: "m_tag", type_id: 6, tag: -5 }, StructField { name: "m_snapshotUnitLink", type_id: 79, tag: -4 }, StructField { name: "m_snapshotControlPlayerId", type_id: 59, tag: -3 }, StructField { name: "m_snapshotUpkeepPlayerId", type_id: 59, tag: -2 }, StructField { name: "m_snapshotPoint", type_id: 88, tag: -1 }] }, // 89
    TypeInfo::Choice { min: 0, bits: 2, fields: &[ChoiceField { tag: 0, name: "None", type_id: 85 }, ChoiceField { tag: 1, name: "TargetPoint", type_id: 88 }, ChoiceField { tag: 2, name: "TargetUnit", type_id: 89 }] }, // 90
    TypeInfo::Struct { fields: &[StructField { name: "m_target", type_id: 90, tag: -4 }, StructField { name: "m_time", type_id: 87, tag: -3 }, StructField { name: "m_verb", type_id: 29, tag: -2 }, StructField { name: "m_arguments", type_id: 29, tag: -1 }] }, // 91
    TypeInfo::Struct { fields: &[StructField { name: "m_data", type_id: 91, tag: -1 }] }, // 92
    TypeInfo::Int { min: 0, bits: 25 }, // 93
    TypeInfo::Struct { fields: &[StructField { name: "m_abilLink", type_id: 79, tag: -3 }, StructField { name: "m_abilCmdIndex", type_id: 2, tag: -2 }, StructField { name: "m_abilCmdData", type_id: 25, tag: -1 }] }, // 94
    TypeInfo::Optional { type_id: 94 }, // 95
    TypeInfo::Choice { min: 0, bits: 2, fields: &[ChoiceField { tag: 0, name: "None", type_id: 85 }, ChoiceField { tag: 1, name: "TargetPoint", type_id: 88 }, ChoiceField { tag: 2, name: "TargetUnit", type_id: 89 }, ChoiceField { tag: 3, name: "Data", type_id: 6 }] }, // 96
    TypeInfo::Struct { fields: &[StructField { name: "m_cmdFlags", type_id: 93, tag: -6 }, StructField { name: "m_abil", type_id: 95, tag: -5 }, StructField { name: "m_data", type_id: 96, tag: -4 }, StructField { name: "m_sequence", type_id: 83, tag: -3 }, StructField { name: "m_otherUnit", type_id: 43, tag: -2 }, StructField { name: "m_unitGroup", type_id: 43, tag: -1 }] }, // 97
    TypeInfo::Int { min: 0, bits: 9 }, // 98
    TypeInfo::BitArray { min: 0, bits: 9 }, // 99
    TypeInfo::Array { min: 0, bits: 9, type_id: 98 }, // 100
    TypeInfo::Choice { min: 0, bits: 2, fields: &[ChoiceField { tag: 0, name: "None", type_id: 85 }, ChoiceField { tag: 1, name: "Mask", type_id: 99 }, ChoiceField { tag: 2, name: "OneIndices", type_id: 100 }, ChoiceField { tag: 3, name: "ZeroIndices", type_id: 100 }] }, // 101
    TypeInfo::Struct { fields: &[StructField { name: "m_unitLink", type_id: 79, tag: -4 }, StructField { name: "m_subgroupPriority", type_id: 10, tag: -3 }, StructField { name: "m_intraSubgroupPriority", type_id: 10, tag: -2 }, StructField { name: "m_count", type_id: 98, tag: -1 }] }, // 102
    TypeInfo::Array { min: 0, bits: 9, type_id: 102 }, // 103
    TypeInfo::Struct { fields: &[StructField { name: "m_subgroupIndex", type_id: 98, tag: -4 }, StructField { name: "m_removeMask", type_id: 101, tag: -3 }, StructField { name: "m_addSubgroups", type_id: 103, tag: -2 }, StructField { name: "m_addUnitTags", type_id: 64, tag: -1 }] }, // 104
    TypeInfo::Struct { fields: &[StructField { name: "m_controlGroupId", type_id: 1, tag: -2 }, StructField { name: "m_delta", type_id: 104, tag: -1 }] }, // 105
    TypeInfo::Struct { fields: &[StructField { name: "m_controlGroupIndex", type_id: 1, tag: -3 }, StructField { name: "m_controlGroupUpdate", type_id: 12, tag: -2 }, StructField { name: "m_mask", type_id: 101, tag: -1 }] }, // 106
    TypeInfo::Struct { fields: &[StructField { name: "m_count", type_id: 98, tag: -6 }, StructField { name: "m_subgroupCount", type_id: 98, tag: -5 }, StructField { name: "m_activeSubgroupIndex", type_id: 98, tag: -4 }, StructField { name: "m_unitTagsChecksum", type_id: 6, tag: -3 }, StructField { name: "m_subgroupIndicesChecksum", type_id: 6, tag: -2 }, StructField { name: "m_subgroupsChecksum", type_id: 6, tag: -1 }] }, // 107
    TypeInfo::Struct { fields: &[StructField { name: "m_controlGroupId", type_id: 1, tag: -2 }, StructField { name: "m_selectionSyncData", type_id: 107, tag: -1 }] }, // 108
    TypeInfo::Array { min: 0, bits: 3, type_id: 87 }, // 109
    TypeInfo::Struct { fields: &[StructField { name: "m_recipientId", type_id: 1, tag: -2 }, StructField { name: "m_resources", type_id: 109, tag: -1 }] }, // 110
    TypeInfo::Struct { fields: &[StructField { name: "m_chatMessage", type_id: 29, tag: -1 }] }, // 111
    TypeInfo::Int { min: -128, bits: 8 }, // 112
    TypeInfo::Struct { fields: &[StructField { name: "x", type_id: 87, tag: -3 }, StructField { name: "y", type_id: 87, tag: -2 }, StructField { name: "z", type_id: 87, tag: -1 }] }, // 113
    TypeInfo::Struct { fields: &[StructField { name: "m_beacon", type_id: 112, tag: -9 }, StructField { name: "m_ally", type_id: 112, tag: -8 }, StructField { name: "m_flags", type_id: 112, tag: -7 }, StructField { name: "m_build", type_id: 112, tag: -6 }, StructField { name: "m_targetUnitTag", type_id: 6, tag: -5 }, StructField { name: "m_targetUnitSnapshotUnitLink", type_id: 79, tag: -4 }, StructField { name: "m_targetUnitSnapshotUpkeepPlayerId", type_id: 112, tag: -3 }, StructField { name: "m_targetUnitSnapshotControlPlayerId", type_id: 112, tag: -2 }, StructField { name: "m_targetPoint", type_id: 113, tag: -1 }] }, // 114
    TypeInfo::Struct { fields: &[StructField { name: "m_speed", type_id: 12, tag: -1 }] }, // 115
    TypeInfo::Struct { fields: &[StructField { name: "m_delta", type_id: 112, tag: -1 }] }, // 116
    TypeInfo::Struct { fields: &[StructField { name: "x", type_id: 87, tag: -2 }, StructField { name: "y", type_id: 87, tag: -1 }] }, // 117
    TypeInfo::Struct { fields: &[StructField { name: "m_point", type_id: 117, tag: -4 }, StructField { name: "m_unit", type_id: 6, tag: -3 }, StructField { name: "m_pingedMinimap", type_id: 13, tag: -2 }, StructField { name: "m_option", type_id: 87, tag: -1 }] }, // 118
    TypeInfo::Struct { fields: &[StructField { name: "m_verb", type_id: 29, tag: -2 }, StructField { name: "m_arguments", type_id: 29, tag: -1 }] }, // 119
    TypeInfo::Struct { fields: &[StructField { name: "m_alliance", type_id: 6, tag: -2 }, StructField { name: "m_control", type_id: 6, tag: -1 }] }, // 120
    TypeInfo::Struct { fields: &[StructField { name: "m_unitTag", type_id: 6, tag: -1 }] }, // 121
    TypeInfo::Struct { fields: &[StructField { name: "m_unitTag", type_id: 6, tag: -2 }, StructField { name: "m_flags", type_id: 10, tag: -1 }] }, // 122
    TypeInfo::Struct { fields: &[StructField { name: "m_conversationId", type_id: 87, tag: -2 }, StructField { name: "m_replyId", type_id: 87, tag: -1 }] }, // 123
    TypeInfo::Optional { type_id: 20 }, // 124
    TypeInfo::Struct { fields: &[StructField { name: "m_gameUserId", type_id: 1, tag: -6 }, StructField { name: "m_observe", type_id: 24, tag: -5 }, StructField { name: "m_name", type_id: 9, tag: -4 }, StructField { name: "m_toonHandle", type_id: 124, tag: -3 }, StructField { name: "m_clanTag", type_id: 41, tag: -2 }, StructField { name: "m_clanLogo", type_id: 42, tag: -1 }] }, // 125
    TypeInfo::Array { min: 0, bits: 5, type_id: 125 }, // 126
    TypeInfo::Int { min: 0, bits: 1 }, // 127
    TypeInfo::Struct { fields: &[StructField { name: "m_userInfos", type_id: 126, tag: -2 }, StructField { name: "m_method", type_id: 127, tag: -1 }] }, // 128
    TypeInfo::Struct { fields: &[StructField { name: "m_purchaseItemId", type_id: 87, tag: -1 }] }, // 129
    TypeInfo::Struct { fields: &[StructField { name: "m_difficultyLevel", type_id: 87, tag: -1 }] }, // 130
    TypeInfo::Choice { min: 0, bits: 3, fields: &[ChoiceField { tag: 0, name: "None", type_id: 85 }, ChoiceField { tag: 1, name: "Checked", type_id: 13 }, ChoiceField { tag: 2, name: "ValueChanged", type_id: 6 }, ChoiceField { tag: 3, name: "SelectionChanged", type_id: 87 }, ChoiceField { tag: 4, name: "TextChanged", type_id: 30 }, ChoiceField { tag: 5, name: "MouseButton", type_id: 6 }] }, // 131
    TypeInfo::Struct { fields: &[StructField { name: "m_controlId", type_id: 87, tag: -3 }, StructField { name: "m_eventType", type_id: 87, tag: -2 }, StructField { name: "m_eventData", type_id: 131, tag: -1 }] }, // 132
    TypeInfo::Struct { fields: &[StructField { name: "m_soundHash", type_id: 6, tag: -2 }, StructField { name: "m_length", type_id: 6, tag: -1 }] }, // 133
    TypeInfo::Array { min: 0, bits: 7, type_id: 6 }, // 134
    TypeInfo::Struct { fields: &[StructField { name: "m_soundHash", type_id: 134, tag: -2 }, StructField { name: "m_length", type_id: 134, tag: -1 }] }, // 135
    TypeInfo::Struct { fields: &[StructField { name: "m_syncInfo", type_id: 135, tag: -1 }] }, // 136
    TypeInfo::Struct { fields: &[StructField { name: "m_queryId", type_id: 79, tag: -3 }, StructField { name: "m_lengthMs", type_id: 6, tag: -2 }, StructField { name: "m_finishGameLoop", type_id: 6, tag: -1 }] }, // 137
    TypeInfo::Struct { fields: &[StructField { name: "m_queryId", type_id: 79, tag: -2 }, StructField { name: "m_lengthMs", type_id: 6, tag: -1 }] }, // 138
    TypeInfo::Struct { fields: &[StructField { name: "m_animWaitQueryId", type_id: 79, tag: -1 }] }, // 139
    TypeInfo::Struct { fields: &[StructField { name: "m_sound", type_id: 6, tag: -1 }] }, // 140
    TypeInfo::Struct { fields: &[StructField { name: "m_transmissionId", type_id: 87, tag: -2 }, StructField { name: "m_thread", type_id: 6, tag: -1 }] }, // 141
    TypeInfo::Struct { fields: &[StructField { name: "m_transmissionId", type_id: 87, tag: -1 }] }, // 142
    TypeInfo::Optional { type_id: 80 }, // 143
    TypeInfo::Optional { type_id: 79 }, // 144
    TypeInfo::Optional { type_id: 112 }, // 145
    TypeInfo::Struct { fields: &[StructField { name: "m_target", type_id: 143, tag: -6 }, StructField { name: "m_distance", type_id: 144, tag: -5 }, StructField { name: "m_pitch", type_id: 144, tag: -4 }, StructField { name: "m_yaw", type_id: 144, tag: -3 }, StructField { name: "m_reason", type_id: 145, tag: -2 }, StructField { name: "m_follow", type_id: 13, tag: -1 }] }, // 146
    TypeInfo::Struct { fields: &[StructField { name: "m_skipType", type_id: 127, tag: -1 }] }, // 147
    TypeInfo::Int { min: 0, bits: 11 }, // 148
    TypeInfo::Struct { fields: &[StructField { name: "x", type_id: 148, tag: -2 }, StructField { name: "y", type_id: 148, tag: -1 }] }, // 149
    TypeInfo::Struct { fields: &[StructField { name: "m_button", type_id: 6, tag: -5 }, StructField { name: "m_down", type_id: 13, tag: -4 }, StructField { name: "m_posUI", type_id: 149, tag: -3 }, StructField { name: "m_posWorld", type_id: 88, tag: -2 }, StructField { name: "m_flags", type_id: 112, tag: -1 }] }, // 150
    TypeInfo::Struct { fields: &[StructField { name: "m_posUI", type_id: 149, tag: -3 }, StructField { name: "m_posWorld", type_id: 88, tag: -2 }, StructField { name: "m_flags", type_id: 112, tag: -1 }] }, // 151
    TypeInfo::Struct { fields: &[StructField { name: "m_achievementLink", type_id: 79, tag: -1 }] }, // 152
    TypeInfo::Struct { fields: &[StructField { name: "m_hotkey", type_id: 6, tag: -2 }, StructField { name: "m_down", type_id: 13, tag: -1 }] }, // 153
    TypeInfo::Struct { fields: &[StructField { name: "m_abilLink", type_id: 79, tag: -3 }, StructField { name: "m_abilCmdIndex", type_id: 2, tag: -2 }, StructField { name: "m_state", type_id: 112, tag: -1 }] }, // 154
    TypeInfo::Struct { fields: &[StructField { name: "m_soundtrack", type_id: 6, tag: -1 }] }, // 155
    TypeInfo::Struct { fields: &[StructField { name: "m_planetId", type_id: 87, tag: -1 }] }, // 156
    TypeInfo::Struct { fields: &[StructField { name: "m_key", type_id: 112, tag: -2 }, StructField { name: "m_flags", type_id: 112, tag: -1 }] }, // 157
    TypeInfo::Struct { fields: &[StructField { name: "m_resources", type_id: 109, tag: -1 }] }, // 158
    TypeInfo::Struct { fields: &[StructField { name: "m_fulfillRequestId", type_id: 87, tag: -1 }] }, // 159
    TypeInfo::Struct { fields: &[StructField { name: "m_cancelRequestId", type_id: 87, tag: -1 }] }, // 160
    TypeInfo::Struct { fields: &[StructField { name: "m_error", type_id: 87, tag: -2 }, StructField { name: "m_abil", type_id: 95, tag: -1 }] }, // 161
    TypeInfo::Struct { fields: &[StructField { name: "m_researchItemId", type_id: 87, tag: -1 }] }, // 162
    TypeInfo::Struct { fields: &[StructField { name: "m_mercenaryId", type_id: 87, tag: -1 }] }, // 163
    TypeInfo::Struct { fields: &[StructField { name: "m_battleReportId", type_id: 87, tag: -2 }, StructField { name: "m_difficultyLevel", type_id: 87, tag: -1 }] }, // 164
    TypeInfo::Struct { fields: &[StructField { name: "m_battleReportId", type_id: 87, tag: -1 }] }, // 165
    TypeInfo::Int { min: 0, bits: 19 }, // 166
    TypeInfo::Struct { fields: &[StructField { name: "m_decrementMs", type_id: 166, tag: -1 }] }, // 167
    TypeInfo::Struct { fields: &[StructField { name: "m_portraitId", type_id: 87, tag: -1 }] }, // 168
    TypeInfo::Struct { fields: &[StructField { name: "m_functionName", type_id: 20, tag: -1 }] }, // 169
    TypeInfo::Struct { fields: &[StructField { name: "m_result", type_id: 87, tag: -1 }] }, // 170
    TypeInfo::Struct { fields: &[StructField { name: "m_gameMenuItemIndex", type_id: 87, tag: -1 }] }, // 171
    TypeInfo::Int { min: -32768, bits: 16 }, // 172
    TypeInfo::Struct { fields: &[StructField { name: "m_wheelSpin", type_id: 172, tag: -2 }, StructField { name: "m_flags", type_id: 112, tag: -1 }] }, // 173
    TypeInfo::Struct { fields: &[StructField { name: "m_purchaseCategoryId", type_id: 87, tag: -1 }] }, // 174
    TypeInfo::Struct { fields: &[StructField { name: "m_button", type_id: 79, tag: -1 }] }, // 175
    TypeInfo::Struct { fields: &[StructField { name: "m_cutsceneId", type_id: 87, tag: -2 }, StructField { name: "m_bookmarkName", type_id: 20, tag: -1 }] }, // 176
    TypeInfo::Struct { fields: &[StructField { name: "m_cutsceneId", type_id: 87, tag: -1 }] }, // 177
    TypeInfo::Struct { fields: &[StructField { name: "m_cutsceneId", type_id: 87, tag: -3 }, StructField { name: "m_conversationLine", type_id: 20, tag: -2 }, StructField { name: "m_altConversationLine", type_id: 20, tag: -1 }] }, // 178
    TypeInfo::Struct { fields: &[StructField { name: "m_cutsceneId", type_id: 87, tag: -2 }, StructField { name: "m_conversationLine", type_id: 20, tag: -1 }] }, // 179
    TypeInfo::Struct { fields: &[StructField { name: "m_leaveReason", type_id: 1, tag: -1 }] }, // 180
    TypeInfo::Struct { fields: &[StructField { name: "m_observe", type_id: 24, tag: -7 }, StructField { name: "m_name", type_id: 9, tag: -6 }, StructField { name: "m_toonHandle", type_id: 124, tag: -5 }, StructField { name: "m_clanTag", type_id: 41, tag: -4 }, StructField { name: "m_clanLogo", type_id: 42, tag: -3 }, StructField { name: "m_hijack", type_id: 13, tag: -2 }, StructField { name: "m_hijackCloneGameUserId", type_id: 59, tag: -1 }] }, // 181
    TypeInfo::Optional { type_id: 83 }, // 182
    TypeInfo::Struct { fields: &[StructField { name: "m_state", type_id: 24, tag: -2 }, StructField { name: "m_sequence", type_id: 182, tag: -1 }] }, // 183
    TypeInfo::Struct { fields: &[StructField { name: "m_sequence", type_id: 182, tag: -2 }, StructField { name: "m_target", type_id: 88, tag: -1 }] }, // 184
    TypeInfo::Struct { fields: &[StructField { name: "m_sequence", type_id: 182, tag: -2 }, StructField { name: "m_target", type_id: 89, tag: -1 }] }, // 185
    TypeInfo::Struct { fields: &[StructField { name: "m_catalog", type_id: 10, tag: -4 }, StructField { name: "m_entry", type_id: 79, tag: -3 }, StructField { name: "m_field", type_id: 9, tag: -2 }, StructField { name: "m_value", type_id: 9, tag: -1 }] }, // 186
    TypeInfo::Struct { fields: &[StructField { name: "m_index", type_id: 6, tag: -1 }] }, // 187
    TypeInfo::Struct { fields: &[StructField { name: "m_shown", type_id: 13, tag: -1 }] }, // 188
    TypeInfo::Struct { fields: &[StructField { name: "m_recipient", type_id: 12, tag: -2 }, StructField { name: "m_string", type_id: 30, tag: -1 }] }, // 189
    TypeInfo::Struct { fields: &[StructField { name: "m_recipient", type_id: 12, tag: -2 }, StructField { name: "m_point", type_id: 117, tag: -1 }] }, // 190
    TypeInfo::Struct { fields: &[StructField { name: "m_progress", type_id: 87, tag: -1 }] }, // 191
    TypeInfo::Struct { fields: &[StructField { name: "m_status", type_id: 24, tag: -1 }] }, // 192
    TypeInfo::Struct { fields: &[StructField { name: "m_abilLink", type_id: 79, tag: -3 }, StructField { name: "m_abilCmdIndex", type_id: 2, tag: -2 }, StructField { name: "m_buttonLink", type_id: 79, tag: -1 }] }, // 193
    TypeInfo::Struct { fields: &[StructField { name: "m_behaviorLink", type_id: 79, tag: -2 }, StructField { name: "m_buttonLink", type_id: 79, tag: -1 }] }, // 194
    TypeInfo::Choice { min: 0, bits: 2, fields: &[ChoiceField { tag: 0, name: "None", type_id: 85 }, ChoiceField { tag: 1, name: "Ability", type_id: 193 }, ChoiceField { tag: 2, name: "Behavior", type_id: 194 }, ChoiceField { tag: 3, name: "Vitals", type_id: 172 }] }, // 195
    TypeInfo::Struct { fields: &[StructField { name: "m_announcement", type_id: 195, tag: -3 }, StructField { name: "m_otherUnitTag", type_id: 6, tag: -2 }, StructField { name: "m_unitTag", type_id: 6, tag: -1 }] }, // 196
    TypeInfo::Struct { fields: &[StructField { name: "m_scoreValueMineralsCurrent", type_id: 87, tag: 0 }, StructField { name: "m_scoreValueVespeneCurrent", type_id: 87, tag: 1 }, StructField { name: "m_scoreValueMineralsCollectionRate", type_id: 87, tag: 2 }, StructField { name: "m_scoreValueVespeneCollectionRate", type_id: 87, tag: 3 }, StructField { name: "m_scoreValueWorkersActiveCount", type_id: 87, tag: 4 }, StructField { name: "m_scoreValueMineralsUsedInProgressArmy", type_id: 87, tag: 5 }, StructField { name: "m_scoreValueMineralsUsedInProgressEconomy", type_id: 87, tag: 6 }, StructField { name: "m_scoreValueMineralsUsedInProgressTechnology", type_id: 87, tag: 7 }, StructField { name: "m_scoreValueVespeneUsedInProgressArmy", type_id: 87, tag: 8 }, StructField { name: "m_scoreValueVespeneUsedInProgressEconomy", type_id: 87, tag: 9 }, StructField { name: "m_scoreValueVespeneUsedInProgressTechnology", type_id: 87, tag: 10 }, StructField { name: "m_scoreValueMineralsUsedCurrentArmy", type_id: 87, tag: 11 }, StructField { name: "m_scoreValueMineralsUsedCurrentEconomy", type_id: 87, tag: 12 }, StructField { name: "m_scoreValueMineralsUsedCurrentTechnology", type_id: 87, tag: 13 }, StructField { name: "m_scoreValueVespeneUsedCurrentArmy", type_id: 87, tag: 14 }, StructField { name: "m_scoreValueVespeneUsedCurrentEconomy", type_id: 87, tag: 15 }, StructField { name: "m_scoreValueVespeneUsedCurrentTechnology", type_id: 87, tag: 16 }, StructField { name: "m_scoreValueMineralsLostArmy", type_id: 87, tag: 17 }, StructField { name: "m_scoreValueMineralsLostEconomy", type_id: 87, tag: 18 }, StructField { name: "m_scoreValueMineralsLostTechnology", type_id: 87, tag: 19 }, StructField { name: "m_scoreValueVespeneLostArmy", type_id: 87, tag: 20 }, StructField { name: "m_scoreValueVespeneLostEconomy", type_id: 87, tag: 21 }, StructField { name: "m_scoreValueVespeneLostTechnology", type_id: 87, tag: 22 }, StructField { name: "m_scoreValueMineralsKilledArmy", type_id: 87, tag: 23 }, StructField { name: "m_scoreValueMineralsKilledEconomy", type_id: 87, tag: 24 }, StructField { name: "m_scoreValueMineralsKilledTechnology", type_id: 87, tag: 25 }, StructField { name: "m_scoreValueVespeneKilledArmy", type_id: 87, tag: 26 }, StructField { name: "m_scoreValueVespeneKilledEconomy", type_id: 87, tag: 27 }, StructField { name: "m_scoreValueVespeneKilledTechnology", type_id: 87, tag: 28 }, StructField { name: "m_scoreValueFoodUsed", type_id: 87, tag: 29 }, StructField { name: "m_scoreValueFoodMade", type_id: 87, tag: 30 }, StructField { name: "m_scoreValueMineralsUsedActiveForces", type_id: 87, tag: 31 }, StructField { name: "m_scoreValueVespeneUsedActiveForces", type_id: 87, tag: 32 }, StructField { name: "m_scoreValueMineralsFriendlyFireArmy", type_id: 87, tag: 33 }, StructField { name: "m_scoreValueMineralsFriendlyFireEconomy", type_id: 87, tag: 34 }, StructField { name: "m_scoreValueMineralsFriendlyFireTechnology", type_id: 87, tag: 35 }, StructField { name: "m_scoreValueVespeneFriendlyFireArmy", type_id: 87, tag: 36 }, StructField { name: "m_scoreValueVespeneFriendlyFireEconomy", type_id: 87, tag: 37 }, StructField { name: "m_scoreValueVespeneFriendlyFireTechnology", type_id: 87, tag: 38 }] }, // 197
    TypeInfo::Struct { fields: &[StructField { name: "m_playerId", type_id: 1, tag: 0 }, StructField { name: "m_stats", type_id: 197, tag: 1 }] }, // 198
    TypeInfo::Struct { fields: &[StructField { name: "m_unitTagIndex", type_id: 6, tag: 0 }, StructField { name: "m_unitTagRecycle", type_id: 6, tag: 1 }, StructField { name: "m_unitTypeName", type_id: 29, tag: 2 }, StructField { name: "m_controlPlayerId", type_id: 1, tag: 3 }, StructField { name: "m_upkeepPlayerId", type_id: 1, tag: 4 }, StructField { name: "m_x", type_id: 10, tag: 5 }, StructField { name: "m_y", type_id: 10, tag: 6 }] }, // 199
    TypeInfo::Struct { fields: &[StructField { name: "m_unitTagIndex", type_id: 6, tag: 0 }, StructField { name: "m_unitTagRecycle", type_id: 6, tag: 1 }, StructField { name: "m_x", type_id: 10, tag: 2 }, StructField { name: "m_y", type_id: 10, tag: 3 }] }, // 200
    TypeInfo::Struct { fields: &[StructField { name: "m_unitTagIndex", type_id: 6, tag: 0 }, StructField { name: "m_unitTagRecycle", type_id: 6, tag: 1 }, StructField { name: "m_killerPlayerId", type_id: 59, tag: 2 }, StructField { name: "m_x", type_id: 10, tag: 3 }, StructField { name: "m_y", type_id: 10, tag: 4 }, StructField { name: "m_killerUnitTagIndex", type_id: 43, tag: 5 }, StructField { name: "m_killerUnitTagRecycle", type_id: 43, tag: 6 }] }, // 201
    TypeInfo::Struct { fields: &[StructField { name: "m_unitTagIndex", type_id: 6, tag: 0 }, StructField { name: "m_unitTagRecycle", type_id: 6, tag: 1 }, StructField { name: "m_controlPlayerId", type_id: 1, tag: 2 }, StructField { name: "m_upkeepPlayerId", type_id: 1, tag: 3 }] }, // 202
    TypeInfo::Struct { fields: &[StructField { name: "m_unitTagIndex", type_id: 6, tag: 0 }, StructField { name: "m_unitTagRecycle", type_id: 6, tag: 1 }, StructField { name: "m_unitTypeName", type_id: 29, tag: 2 }] }, // 203
    TypeInfo::Struct { fields: &[StructField { name: "m_playerId", type_id: 1, tag: 0 }, StructField { name: "m_upgradeTypeName", type_id: 29, tag: 1 }, StructField { name: "m_count", type_id: 87, tag: 2 }] }, // 204
    TypeInfo::Struct { fields: &[StructField { name: "m_unitTagIndex", type_id: 6, tag: 0 }, StructField { name: "m_unitTagRecycle", type_id: 6, tag: 1 }] }, // 205
    TypeInfo::Array { min: 0, bits: 10, type_id: 87 }, // 206
    TypeInfo::Struct { fields: &[StructField { name: "m_firstUnitIndex", type_id: 6, tag: 0 }, StructField { name: "m_items", type_id: 206, tag: 1 }] }, // 207
    TypeInfo::Struct { fields: &[StructField { name: "m_playerId", type_id: 1, tag: 0 }, StructField { name: "m_type", type_id: 6, tag: 1 }, StructField { name: "m_userId", type_id: 43, tag: 2 }, StructField { name: "m_slotId", type_id: 43, tag: 3 }] }, // 208
    TypeInfo::Struct { fields: &[StructField { name: "m_key", type_id: 29, tag: 0 }] }, // 209
    TypeInfo::Struct { fields: &[StructField { name: "__parent", type_id: 209, tag: 0 }, StructField { name: "m_value", type_id: 29, tag: 1 }] }, // 210
    TypeInfo::Array { min: 0, bits: 6, type_id: 210 }, // 211
    TypeInfo::Optional { type_id: 211 }, // 212
    TypeInfo::Struct { fields: &[StructField { name: "__parent", type_id: 209, tag: 0 }, StructField { name: "m_value", type_id: 87, tag: 1 }] }, // 213
    TypeInfo::Array { min: 0, bits: 6, type_id: 213 }, // 214
    TypeInfo::Optional { type_id: 214 }, // 215
    TypeInfo::Struct { fields: &[StructField { name: "m_eventName", type_id: 29, tag: 0 }, StructField { name: "m_stringData", type_id: 212, tag: 1 }, StructField { name: "m_intData", type_id: 215, tag: 2 }, StructField { name: "m_fixedData", type_id: 215, tag: 3 }] }, // 216
    TypeInfo::Struct { fields: &[StructField { name: "m_value", type_id: 6, tag: 0 }, StructField { name: "m_time", type_id: 6, tag: 1 }] }, // 217
    TypeInfo::Array { min: 0, bits: 6, type_id: 217 }, // 218
    TypeInfo::Array { min: 0, bits: 5, type_id: 218 }, // 219
    TypeInfo::Struct { fields: &[StructField { name: "m_name", type_id: 29, tag: 0 }, StructField { name: "m_values", type_id: 219, tag: 1 }] }, // 220
    TypeInfo::Array { min: 0, bits: 21, type_id: 220 }, // 221
    TypeInfo::Struct { fields: &[StructField { name: "m_instanceList", type_id: 221, tag: 0 }] }, // 222
];

const GAME_EVENT_TYPES: &[EventType] = &[
    EventType { id: 5, type_id: 78, name: "NNet.Game.SUserFinishedLoadingSyncEvent" },
    EventType { id: 7, type_id: 77, name: "NNet.Game.SUserOptionsEvent" },
    EventType { id: 9, type_id: 70, name: "NNet.Game.SBankFileEvent" },
    EventType { id: 10, type_id: 72, name: "NNet.Game.SBankSectionEvent" },
    EventType { id: 11, type_id: 73, name: "NNet.Game.SBankKeyEvent" },
    EventType { id: 12, type_id: 74, name: "NNet.Game.SBankValueEvent" },
    EventType { id: 13, type_id: 76, name: "NNet.Game.SBankSignatureEvent" },
    EventType { id: 14, type_id: 81, name: "NNet.Game.SCameraSaveEvent" },
    EventType { id: 21, type_id: 82, name: "NNet.Game.SSaveGameEvent" },
    EventType { id: 22, type_id: 78, name: "NNet.Game.SSaveGameDoneEvent" },
    EventType { id: 23, type_id: 78, name: "NNet.Game.SLoadGameDoneEvent" },
    EventType { id: 25, type_id: 84, name: "NNet.Game.SCommandManagerResetEvent" },
    EventType { id: 26, type_id: 92, name: "NNet.Game.SGameCheatEvent" },
    EventType { id: 27, type_id: 97, name: "NNet.Game.SCmdEvent" },
    EventType { id: 28, type_id: 105, name: "NNet.Game.SSelectionDeltaEvent" },
    EventType { id: 29, type_id: 106, name: "NNet.Game.SControlGroupUpdateEvent" },
    EventType { id: 30, type_id: 108, name: "NNet.Game.SSelectionSyncCheckEvent" },
    EventType { id: 31, type_id: 110, name: "NNet.Game.SResourceTradeEvent" },
    EventType { id: 32, type_id: 111, name: "NNet.Game.STriggerChatMessageEvent" },
    EventType { id: 33, type_id: 114, name: "NNet.Game.SAICommunicateEvent" },
    EventType { id: 34, type_id: 115, name: "NNet.Game.SSetAbsoluteGameSpeedEvent" },
    EventType { id: 35, type_id: 116, name: "NNet.Game.SAddAbsoluteGameSpeedEvent" },
    EventType { id: 36, type_id: 118, name: "NNet.Game.STriggerPingEvent" },
    EventType { id: 37, type_id: 119, name: "NNet.Game.SBroadcastCheatEvent" },
    EventType { id: 38, type_id: 120, name: "NNet.Game.SAllianceEvent" },
    EventType { id: 39, type_id: 121, name: "NNet.Game.SUnitClickEvent" },
    EventType { id: 40, type_id: 122, name: "NNet.Game.SUnitHighlightEvent" },
    EventType { id: 41, type_id: 123, name: "NNet.Game.STriggerReplySelectedEvent" },
    EventType { id: 43, type_id: 128, name: "NNet.Game.SHijackReplayGameEvent" },
    EventType { id: 44, type_id: 78, name: "NNet.Game.STriggerSkippedEvent" },
    EventType { id: 45, type_id: 133, name: "NNet.Game.STriggerSoundLengthQueryEvent" },
    EventType { id: 46, type_id: 140, name: "NNet.Game.STriggerSoundOffsetEvent" },
    EventType { id: 47, type_id: 141, name: "NNet.Game.STriggerTransmissionOffsetEvent" },
    EventType { id: 48, type_id: 142, name: "NNet.Game.STriggerTransmissionCompleteEvent" },
    EventType { id: 49, type_id: 146, name: "NNet.Game.SCameraUpdateEvent" },
    EventType { id: 50, type_id: 78, name: "NNet.Game.STriggerAbortMissionEvent" },
    EventType { id: 51, type_id: 129, name: "NNet.Game.STriggerPurchaseMadeEvent" },
    EventType { id: 52, type_id: 78, name: "NNet.Game.STriggerPurchaseExitEvent" },
    EventType { id: 53, type_id: 130, name: "NNet.Game.STriggerPlanetMissionLaunchedEvent" },
    EventType { id: 54, type_id: 78, name: "NNet.Game.STriggerPlanetPanelCanceledEvent" },
    EventType { id: 55, type_id: 132, name: "NNet.Game.STriggerDialogControlEvent" },
    EventType { id: 56, type_id: 136, name: "NNet.Game.STriggerSoundLengthSyncEvent" },
    EventType { id: 57, type_id: 147, name: "NNet.Game.STriggerConversationSkippedEvent" },
    EventType { id: 58, type_id: 150, name: "NNet.Game.STriggerMouseClickedEvent" },
    EventType { id: 59, type_id: 151, name: "NNet.Game.STriggerMouseMovedEvent" },
    EventType { id: 60, type_id: 152, name: "NNet.Game.SAchievementAwardedEvent" },
    EventType { id: 61, type_id: 153, name: "NNet.Game.STriggerHotkeyPressedEvent" },
    EventType { id: 62, type_id: 154, name: "NNet.Game.STriggerTargetModeUpdateEvent" },
    EventType { id: 63, type_id: 78, name: "NNet.Game.STriggerPlanetPanelReplayEvent" },
    EventType { id: 64, type_id: 155, name: "NNet.Game.STriggerSoundtrackDoneEvent" },
    EventType { id: 65, type_id: 156, name: "NNet.Game.STriggerPlanetMissionSelectedEvent" },
    EventType { id: 66, type_id: 157, name: "NNet.Game.STriggerKeyPressedEvent" },
    EventType { id: 67, type_id: 169, name: "NNet.Game.STriggerMovieFunctionEvent" },
    EventType { id: 68, type_id: 78, name: "NNet.Game.STriggerPlanetPanelBirthCompleteEvent" },
    EventType { id: 69, type_id: 78, name: "NNet.Game.STriggerPlanetPanelDeathCompleteEvent" },
    EventType { id: 70, type_id: 158, name: "NNet.Game.SResourceRequestEvent" },
    EventType { id: 71, type_id: 159, name: "NNet.Game.SResourceRequestFulfillEvent" },
    EventType { id: 72, type_id: 160, name: "NNet.Game.SResourceRequestCancelEvent" },
    EventType { id: 73, type_id: 78, name: "NNet.Game.STriggerResearchPanelExitEvent" },
    EventType { id: 74, type_id: 78, name: "NNet.Game.STriggerResearchPanelPurchaseEvent" },
    EventType { id: 75, type_id: 162, name: "NNet.Game.STriggerResearchPanelSelectionChangedEvent" },
    EventType { id: 76, type_id: 161, name: "NNet.Game.STriggerCommandErrorEvent" },
    EventType { id: 77, type_id: 78, name: "NNet.Game.STriggerMercenaryPanelExitEvent" },
    EventType { id: 78, type_id: 78, name: "NNet.Game.STriggerMercenaryPanelPurchaseEvent" },
    EventType { id: 79, type_id: 163, name: "NNet.Game.STriggerMercenaryPanelSelectionChangedEvent" },
    EventType { id: 80, type_id: 78, name: "NNet.Game.STriggerVictoryPanelExitEvent" },
    EventType { id: 81, type_id: 78, name: "NNet.Game.STriggerBattleReportPanelExitEvent" },
    EventType { id: 82, type_id: 164, name: "NNet.Game.STriggerBattleReportPanelPlayMissionEvent" },
    EventType { id: 83, type_id: 165, name: "NNet.Game.STriggerBattleReportPanelPlaySceneEvent" },
    EventType { id: 84, type_id: 165, name: "NNet.Game.STriggerBattleReportPanelSelectionChangedEvent" },
    EventType { id: 85, type_id: 130, name: "NNet.Game.STriggerVictoryPanelPlayMissionAgainEvent" },
    EventType { id: 86, type_id: 78, name: "NNet.Game.STriggerMovieStartedEvent" },
    EventType { id: 87, type_id: 78, name: "NNet.Game.STriggerMovieFinishedEvent" },
    EventType { id: 88, type_id: 167, name: "NNet.Game.SDecrementGameTimeRemainingEvent" },
    EventType { id: 89, type_id: 168, name: "NNet.Game.STriggerPortraitLoadedEvent" },
    EventType { id: 90, type_id: 170, name: "NNet.Game.STriggerCustomDialogDismissedEvent" },
    EventType { id: 91, type_id: 171, name: "NNet.Game.STriggerGameMenuItemSelectedEvent" },
    EventType { id: 92, type_id: 173, name: "NNet.Game.STriggerMouseWheelEvent" },
    EventType { id: 93, type_id: 129, name: "NNet.Game.STriggerPurchasePanelSelectedPurchaseItemChangedEvent" },
    EventType { id: 94, type_id: 174, name: "NNet.Game.STriggerPurchasePanelSelectedPurchaseCategoryChangedEvent" },
    EventType { id: 95, type_id: 175, name: "NNet.Game.STriggerButtonPressedEvent" },
    EventType { id: 96, type_id: 78, name: "NNet.Game.STriggerGameCreditsFinishedEvent" },
    EventType { id: 97, type_id: 176, name: "NNet.Game.STriggerCutsceneBookmarkFiredEvent" },
    EventType { id: 98, type_id: 177, name: "NNet.Game.STriggerCutsceneEndSceneFiredEvent" },
    EventType { id: 99, type_id: 178, name: "NNet.Game.STriggerCutsceneConversationLineEvent" },
    EventType { id: 100, type_id: 179, name: "NNet.Game.STriggerCutsceneConversationLineMissingEvent" },
    EventType { id: 101, type_id: 180, name: "NNet.Game.SGameUserLeaveEvent" },
    EventType { id: 102, type_id: 181, name: "NNet.Game.SGameUserJoinEvent" },
    EventType { id: 103, type_id: 183, name: "NNet.Game.SCommandManagerStateEvent" },
    EventType { id: 104, type_id: 184, name: "NNet.Game.SCmdUpdateTargetPointEvent" },
    EventType { id: 105, type_id: 185, name: "NNet.Game.SCmdUpdateTargetUnitEvent" },
    EventType { id: 106, type_id: 137, name: "NNet.Game.STriggerAnimLengthQueryByNameEvent" },
    EventType { id: 107, type_id: 138, name: "NNet.Game.STriggerAnimLengthQueryByPropsEvent" },
    EventType { id: 108, type_id: 139, name: "NNet.Game.STriggerAnimOffsetEvent" },
    EventType { id: 109, type_id: 186, name: "NNet.Game.SCatalogModifyEvent" },
    EventType { id: 110, type_id: 187, name: "NNet.Game.SHeroTalentTreeSelectedEvent" },
    EventType { id: 111, type_id: 78, name: "NNet.Game.STriggerProfilerLoggingFinishedEvent" },
    EventType { id: 112, type_id: 188, name: "NNet.Game.SHeroTalentTreeSelectionPanelToggledEvent" },
];

const MESSAGE_EVENT_TYPES: &[EventType] = &[
    EventType { id: 0, type_id: 189, name: "NNet.Game.SChatMessage" },
    EventType { id: 1, type_id: 190, name: "NNet.Game.SPingMessage" },
    EventType { id: 2, type_id: 191, name: "NNet.Game.SLoadingProgressMessage" },
    EventType { id: 3, type_id: 78, name: "NNet.Game.SServerPingMessage" },
    EventType { id: 4, type_id: 192, name: "NNet.Game.SReconnectNotifyMessage" },
    EventType { id: 5, type_id: 196, name: "NNet.Game.SPlayerAnnounceMessage" },
];

const TRACKER_EVENT_TYPES: &[EventType] = &[
    EventType { id: 0, type_id: 198, name: "NNet.Replay.Tracker.SPlayerStatsEvent" },
    EventType { id: 1, type_id: 199, name: "NNet.Replay.Tracker.SUnitBornEvent" },
    EventType { id: 2, type_id: 201, name: "NNet.Replay.Tracker.SUnitDiedEvent" },
    EventType { id: 3, type_id: 202, name: "NNet.Replay.Tracker.SUnitOwnerChangeEvent" },
    EventType { id: 4, type_id: 203, name: "NNet.Replay.Tracker.SUnitTypeChangeEvent" },
    EventType { id: 5, type_id: 204, name: "NNet.Replay.Tracker.SUpgradeEvent" },
    EventType { id: 6, type_id: 199, name: "NNet.Replay.Tracker.SUnitInitEvent" },
    EventType { id: 7, type_id: 205, name: "NNet.Replay.Tracker.SUnitDoneEvent" },
    EventType { id: 8, type_id: 207, name: "NNet.Replay.Tracker.SUnitPositionsEvent" },
    EventType { id: 9, type_id: 208, name: "NNet.Replay.Tracker.SPlayerSetupEvent" },
    EventType { id: 10, type_id: 216, name: "NNet.Replay.Tracker.SStatGameEvent" },
    EventType { id: 11, type_id: 222, name: "NNet.Replay.Tracker.SScoreResultEvent" },
    EventType { id: 12, type_id: 200, name: "NNet.Replay.Tracker.SUnitRevivedEvent" },
];

pub const PROTOCOL: Protocol = Protocol {
    typeinfos: TYPEINFOS,
    game_event_types: GAME_EVENT_TYPES,
    message_event_types: MESSAGE_EVENT_TYPES,
    tracker_event_types: TRACKER_EVENT_TYPES,
    game_eventid_typeid: 0,
    message_eventid_typeid: 1,
    tracker_eventid_typeid: 2,
    svaruint32_typeid: 7,
    replay_userid_typeid: 8,
    replay_header_typeid: 18,
    game_details_typeid: 40,
    replay_initdata_typeid: 69,
};
