import { highFpsAtom, siAtom } from '@/atoms';
import { Switch } from '@/components/switch';
import { useAnimationFrame } from '@/hooks/use-animation-frame';
import { useSetTheme } from '@/hooks/use-set-theme';
import { useQuery } from '@tanstack/react-query';
import { useAtom } from 'jotai';
import { useState } from 'react';
import './static.css';

const formatUptime = (value: number) => {
  const seconds = String(Math.floor(value % 60)).padStart(2, '0');
  const minutes = String(Math.floor((value / 60) % 60)).padStart(2, '0');
  const hours = String(Math.floor((value / (60 * 60)) % 24)).padStart(2, '0');
  const days = Math.floor((value / (60 * 60 * 24)) % 365);
  const years = Math.floor(value / (60 * 60 * 24 * 365));

  let formatted = '';

  if (years >= 1) {
    formatted += `${years}y `;
  }

  if (days >= 1 || years >= 1) {
    formatted += `${days}d `;
  }

  return `${formatted}${hours}:${minutes}:${seconds}`;
};

const formatHardware = ({ vendor, name }: HardwareInfo) => [vendor, name].filter(Boolean).join(' ');

const Uptime = ({ boot_time }: { boot_time: number }) => {
  const [uptime, setUptime] = useState(formatUptime(Date.now() / 1000 - boot_time));

  useAnimationFrame(() => setUptime(formatUptime(Date.now() / 1000 - boot_time)), 1);

  return (
    <>
      <small>Uptime</small>
      <h3>{uptime}</h3>
    </>
  );
};

export const Static = () => {
  const { data: staticData } = useQuery<StaticData>({ queryKey: ['static'] });
  const [dark, setDark] = useState(window.matchMedia('(prefers-color-scheme: dark)').matches);
  const [highFps, setHighFps] = useAtom(highFpsAtom);
  const [isSi, setIsSi] = useAtom(siAtom);

  useSetTheme(dark);

  const product = staticData && formatHardware(staticData.product);
  const motherboard = staticData && formatHardware(staticData.motherboard);

  return (
    staticData && (
      <div className='static-card'>
        <h2>{staticData.host_name}</h2>

        <div className='static-info'>
          <small>OS</small>
          <h3>
            {staticData.name} {staticData.os_version}
          </h3>

          <small>Kernel</small>
          <h3>{staticData.kernel_version}</h3>

          {product && (
            <>
              <small>Machine</small>
              <h3>{product}</h3>
            </>
          )}

          {motherboard && (
            <>
              <small>Motherboard</small>
              <h3>{motherboard}</h3>
            </>
          )}

          {staticData.boot_time && <Uptime boot_time={staticData.boot_time} />}
        </div>

        <div className='switches'>
          <Switch
            checked={dark}
            label={`${dark ? 'Dark' : 'Light'} theme`}
            onChange={({ target }) => setDark(target.checked)}
          />

          <Switch
            checked={highFps}
            label={`${highFps ? 'High' : 'Low'} FPS`}
            onChange={({ target }) => setHighFps(target.checked)}
          />

          <Switch
            checked={isSi}
            label={`Powers of ${isSi ? 10 : 2}`}
            onChange={({ target }) => setIsSi(target.checked)}
          />
        </div>
      </div>
    )
  );
};
