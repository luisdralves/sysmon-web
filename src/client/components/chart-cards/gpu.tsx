import { historyAtom, siAtom } from '@/atoms';
import { useQuery } from '@tanstack/react-query';
import { useAtomValue } from 'jotai';
import { useRef } from 'react';
import { ChartCard } from './common/card';

export const Gpu = () => {
  const { data: staticData } = useQuery<StaticData>({ queryKey: ['static'] });
  const { data: dynamicData } = useQuery<HistorySlice>({ queryKey: ['dynamic'] });
  const isSi = useAtomValue(siAtom);
  const history = useAtomValue(historyAtom);
  const hasUsedMemory = useRef(false);

  if (history.current?.data.some(slice => slice.gpu_mem.some(used => (used ?? 0) > 0))) {
    hasUsedMemory.current = true;
  }

  if (!staticData?.gpus.length) {
    return null;
  }

  const { gpus } = staticData;
  const labels = gpus.map(({ vendor, model }, index) => model ?? vendor ?? `GPU ${index}`);
  const totals = gpus.map(({ total_memory }) => total_memory);
  const hasUsage = dynamicData?.gpu.some(usage => usage !== null);
  const hasMemory = hasUsedMemory.current && totals.some(total => total !== null);

  return (
    <>
      {hasUsage && (
        <ChartCard
          title='GPU'
          legend={{ labels }}
          hueOffset={180}
          domain={[0, 100]}
          hardDomain
          formatOptions={{ prefix: false, units: '%' }}
          dataKey={'gpu'}
          total={gpus.length}
        />
      )}

      {hasMemory && (
        <ChartCard
          title='GPU memory'
          legend={{ labels, totals }}
          hueOffset={180}
          domain={[0, Math.max(...totals.map(total => total ?? 0))]}
          hardDomain
          formatOptions={{ units: 'B', ...(isSi && { si: true }) }}
          dataKey={'gpu_mem'}
          total={gpus.length}
        />
      )}
    </>
  );
};
