import { siAtom } from '@/atoms';
import { Switch } from '@/components/switch';
import { getTextColor } from '@/utils/colors';
import { formatValue } from '@/utils/format';
import { useQuery } from '@tanstack/react-query';
import { useAtomValue } from 'jotai';
import { useState } from 'react';
import { ChartCard } from './common/card';
import './disks.css';

const hueOffset = 120;

export const Disks = () => {
  const { data: staticData } = useQuery<StaticData>({ queryKey: ['static'] });
  const { data: dynamicData } = useQuery<HistorySlice>({ queryKey: ['dynamic'] });
  const isSi = useAtomValue(siAtom);
  const [visibleGroups, setVisibleGroups] = useState([0]);

  if (!staticData) {
    return null;
  }

  const groups = ['Total', ...staticData.disk_groups];
  const total = groups.length * 2;
  const formatOptions = { units: 'B/s', ...(isSi && { si: true }) };
  const seriesOf = (group: number) => [group, groups.length + group];

  const toggleGroup = (group: number) =>
    setVisibleGroups(current =>
      current.includes(group) ? current.filter(other => other !== group) : [...current, group].sort((a, b) => a - b),
    );

  return (
    <ChartCard
      title='Disk activity'
      subtitle={
        <div className='legend-wrapper disk-groups'>
          {groups.map((label, group) => (
            <div key={label}>
              <Switch checked={visibleGroups.includes(group)} label={label} onChange={() => toggleGroup(group)} />
              <h4>
                {seriesOf(group).map((index, position) => (
                  <span key={index} style={{ color: getTextColor((hueOffset + (360 * index) / total) % 360) }}>
                    {`${position ? 'W' : 'R'} ${formatValue(dynamicData?.disks[index] ?? 0, formatOptions)}`}
                  </span>
                ))}
              </h4>
            </div>
          ))}
        </div>
      }
      hueOffset={hueOffset}
      formatOptions={formatOptions}
      dataKey={'disks'}
      total={total}
      series={visibleGroups.flatMap(seriesOf)}
    />
  );
};
