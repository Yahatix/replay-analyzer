import type {
    ReplayElimination,
    ReplayHeader,
    ReplayMatchStats,
    ReplayMeta,
    ReplayTeamMatchStats,
  } from "replay-reader";

export interface ReplayFile {
    meta: ReplayMeta;
    header: ReplayHeader;
    matchStats: ReplayMatchStats | undefined;
    teamMatchStats: ReplayTeamMatchStats | undefined;
    eliminations: ReplayElimination[];
    playerNames?: string[]
  }