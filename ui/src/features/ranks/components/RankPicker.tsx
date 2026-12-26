import Select from '@sunkwi/steam-kit/components/Select';

import { run } from '$api/commands';
import { useSnapshot } from '$api/snapshot.queries';
import type { AccountDto } from '$bindings/AccountDto';
import { RankKind } from '$bindings/RankKind';
import { t } from '$i18n/i18n';

import RankSelect from './RankSelect';
import RatingField from './RatingField';

type RankPickerPropsType = {
  account: AccountDto;
};

const RankPicker = ({
  account,
}: RankPickerPropsType) => {
  const templates = useSnapshot((snapshot) => snapshot.rank_templates) ?? [];
  const template = templates.find(({
    id,
  }) => id === account.rank_template) ?? templates[0];

  if (!template) {
    return null;
  }

  const save = (rank: string, templateId: string): void => {
    void run('set_rank', {
      rank,
      steamId: account.steam_id,
      template: templateId,
    });
  };

  return (
    <div className="flex flex-col gap-2">
      <Select
        className="min-w-0"
        label={t.rank_label()}
        // ! A rank means nothing in another game.
        onChange={(id) => save('', id)}
        options={templates.map(({
          id,
          label,
        }) => ({
          label,
          value: id,
        }))}
        value={template.id}
      />
      {template.kind === RankKind.RATING
        ? <RatingField account={account} highest={template.max_rating} onSave={(rating) => save(rating, template.id)} />
        : <RankSelect account={account} onChange={(rank) => save(rank, template.id)} template={template} />}
    </div>
  );
};

export default RankPicker;
