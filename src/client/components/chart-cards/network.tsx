import { siAtom } from '@/atoms';
import { useQuery } from '@tanstack/react-query';
import { useAtomValue } from 'jotai';
import { ChartCard } from './common/card';

export const Network = () => {
  const { data: staticData } = useQuery<StaticData>({ queryKey: ['static'] });
  const isSi = useAtomValue(siAtom);

  return (
    <ChartCard
      title='Network'
      legend={{
        labels: ['Down', 'Up'],
        ...(staticData?.net_link_speed && { totals: staticData.net_link_speed }),
      }}
      hueOffset={60}
      formatOptions={{ units: 'B/s', ...(isSi && { si: true }) }}
      dataKey={'net'}
      total={2}
    />
  );
};
