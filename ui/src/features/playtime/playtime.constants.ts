export enum ReportColumn {
  ACCOUNT = 'ACCOUNT',
  ACCOUNTS = 'ACCOUNTS',
  APP_ID = 'APP_ID',
  COVERAGE = 'COVERAGE',
  DATE = 'DATE',
  DURATION = 'DURATION',
  END = 'END',
  ENDED = 'ENDED',
  GAME = 'GAME',
  GAMES = 'GAMES',
  LOGIN_NAME = 'LOGIN_NAME',
  PLAYTIME = 'PLAYTIME',
  SESSIONS = 'SESSIONS',
  STARTED = 'STARTED',
  STATUS = 'STATUS',
}

export enum ReportColumnFit {
  NAME = 'NAME',
  TEXT = 'TEXT',
  VALUE = 'VALUE',
}

export enum ReportTab {
  ACCOUNT = 'ACCOUNT',
  DAILY = 'DAILY',
  GAME = 'GAME',
  HISTORY = 'HISTORY',
}

export enum ReportRange {
  MONTH = 30,
  QUARTER = 90,
  WEEK = 7,
}

export const REPORT_RANGES = [
  ReportRange.WEEK,
  ReportRange.MONTH,
  ReportRange.QUARTER,
] as const;
