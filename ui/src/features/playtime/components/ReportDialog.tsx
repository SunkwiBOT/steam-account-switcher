import AppDialog from '@sunkwi/steam-kit/components/AppDialog';
import MessageText from '@sunkwi/steam-kit/components/MessageText';
import useKitAccount from '@sunkwi/steam-kit/hooks/useKitAccount';
import Button, { ButtonSize, ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import {
  DialogFooter,
  DialogHeader,
  DialogSize,
  DialogText,
} from '@sunkwi/steam-kit/primitives/dialog';
import Notice, { NoticeVariant } from '@sunkwi/steam-kit/primitives/notice';
import { rich } from '@sunkwi/steam-kit/utils/messages.utils';
import { Timer, X } from 'lucide-react';

import { TALL_DIALOG } from '$components/common/dialog.styles';
import { DialogId } from '$constants/dialogs.constants';
import { t } from '$i18n/i18n';

import { closeReport, useReportStore } from '../report.store';
import {
  reportNotice,
  reportStatistics,
  reportSummary,
} from '../report-texts.utils';
import ReportTabs from './ReportTabs';

const ReportDialog = () => {
  const report = useReportStore((store) => store.report);
  const account = useKitAccount(report?.account_id ?? null);

  if (!report) {
    return null;
  }

  return (
    <AppDialog className={TALL_DIALOG} id={DialogId.REPORT} onClose={closeReport} size={DialogSize.WIDE}>
      <DialogHeader
        close={{
          disabled: false,
          label: t.common_close(),
          onClick: closeReport,
        }}
        icon={Timer}
        title={report.machine ? t.report_machine_title() : t.playtime_local()}
      />
      {/* ! As wide as the dialog lets it: the focus ring of a tab would be cut. */}
      <div className="-mx-1 flex min-h-0 flex-auto flex-col gap-4 overflow-y-auto px-1">
        <DialogText>
          <MessageText
            account={account}
            content={account
              ? rich(t.report_account_description, {
                  account: account.display_name,
                })
              : t.report_machine_subtitle()}
          />
        </DialogText>
        <p className="py-1 text-body text-positive"><MessageText content={reportSummary(report)} /></p>
        <p className="py-0.5 text-note/4 text-muted-foreground"><MessageText content={reportStatistics(report)} /></p>
        <Notice variant={NoticeVariant.INFO}><MessageText content={reportNotice(report)} /></Notice>
        <ReportTabs report={report} />
      </div>
      <DialogFooter>
        <Button icon={X} onClick={closeReport} size={ButtonSize.DEFAULT} variant={ButtonVariant.DEFAULT}>
          {t.common_close()}
        </Button>
      </DialogFooter>
    </AppDialog>
  );
};

export default ReportDialog;
