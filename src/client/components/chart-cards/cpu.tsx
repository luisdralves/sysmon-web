import { useQuery } from '@tanstack/react-query';
import { ChartCard } from './common/card';

export const Cpu = () => {
  const { data: staticData } = useQuery<StaticData>({ queryKey: ['static'] });

  if (!staticData) {
    return null;
  }

  const { brand, cores, threads } = staticData.cpu;
  const details = [cores && `${cores} cores`, `${threads} threads`].filter(Boolean);

  return (
    <ChartCard
      title='CPU'
      subtitle={
        <h3>
          {brand}
          <small>{` (${details.join(', ')})`}</small>
        </h3>
      }
      domain={[0, 100]}
      hardDomain
      formatOptions={{ prefix: false, units: '%' }}
      dataKey={'cpu'}
      total={staticData.cpu.threads}
    />
  );
};
