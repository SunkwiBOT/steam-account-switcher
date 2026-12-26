import Avatar from '@sunkwi/steam-kit/components/Avatar';
import MessageText from '@sunkwi/steam-kit/components/MessageText';
import type { MessageType } from '@sunkwi/steam-kit/types/messages.types';
import type { AvatarSourceType } from '@sunkwi/steam-kit/types/people.types';
import { cn } from '@sunkwi/steam-kit/utils/css.utils';
import { plain } from '@sunkwi/steam-kit/utils/messages.utils';
import { tooltip } from '@sunkwi/steam-kit/utils/tooltip.utils';
import { useState } from 'react';

import { type ReportColumn, ReportColumnFit } from '../playtime.constants';
import ReportTableEnd from './ReportTableEnd';

const AVATAR_SIZE = 24;
const ROWS_AT_ONCE = 100;

// ! A table never gives a cell less than its text on one line, cut or not. A grid says how little is
// enough.
const NAME_CELL = 'grid grid-cols-[minmax(--spacing(16),1fr)] items-center gap-1 has-data-[slot=avatar]:grid-cols-[auto_minmax(--spacing(16),1fr)]';

export type ReportColumnType<Row> = {
  fit: ReportColumnFit;
  id: ReportColumn;
  label: string;
  person?: (row: Row) => AvatarSourceType;
  text: (row: Row) => MessageType;
};

type ReportTablePropsType<Row> = {
  className?: string;
  columns: readonly ReportColumnType<Row>[];
  empty: string;
  hint?: (row: Row) => MessageType;
  idOf: (row: Row) => string;
  rows: readonly Row[];
};

const ReportTable = <Row,>({
  className,
  columns,
  empty,
  hint,
  idOf,
  rows,
}: ReportTablePropsType<Row>) => {
  const [
    drawn,
    setDrawn,
  ] = useState(ROWS_AT_ONCE);

  if (rows.length === 0) {
    return <p className="p-6 text-center text-muted-foreground">{empty}</p>;
  }

  const drawCell = (row: Row, {
    fit,
    id,
    person,
    text,
  }: ReportColumnType<Row>, rowHint: MessageType | undefined) => {
    const content = text(row);
    const label = typeof content === 'string';
    const message = <MessageText content={label ? plain(content) : content} />;

    return (
      <td
        className={cn('px-1.5 py-1 align-middle text-foreground shadow-table-row', fit === ReportColumnFit.VALUE && 'whitespace-nowrap')}
        data-tooltip={label && rowHint === undefined ? content : undefined}
        key={id}
        ref={tooltip(rowHint ?? (label ? null : content))}
      >
        {fit === ReportColumnFit.NAME
          ? (
              <span className={NAME_CELL}>
                {person && <Avatar className="text-sm" person={person(row)} size={AVATAR_SIZE} />}
                <span className="truncate">{message}</span>
              </span>
            )
          : message}
      </td>
    );
  };

  // ! Separate borders keep the header painted over the rows: with collapsed ones, WebKit draws the
  // rows above it.
  return (
    <>
      <table className={cn('w-full border-separate border-spacing-0', className)}>
        <thead>
          <tr>
            {columns.map(({
              id,
              label,
            }) => (
              <th
                className="sticky top-0 z-5 bg-panel px-1.5 py-2 text-left font-bold break-keep text-primary shadow-table-head"
                key={id}
              >
                {label}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.slice(0, drawn).map((row) => {
            const rowHint = hint?.(row);

            return (
              <tr className="h-12 even:bg-surface hover:bg-surface-hover" key={idOf(row)}>
                {columns.map((column) => drawCell(row, column, rowHint))}
              </tr>
            );
          })}
        </tbody>
      </table>
      {drawn < rows.length && <ReportTableEnd key={drawn} onReached={() => setDrawn(drawn + ROWS_AT_ONCE)} />}
    </>
  );
};

export default ReportTable;
