type HardwareInfo = {
  vendor: string | null;
  name: string | null;
};

type StaticData = {
  boot_time: number | null;
  components: string[];
  cpu: {
    brand: string;
    name: string;
    vendor_id: string;
    cores: number | null;
    threads: number;
  };
  gpus: {
    vendor: string | null;
    model: string | null;
    total_memory: number | null;
  }[];
  host_name: string | null;
  kernel_version: string | null;
  kernel_long_version: string | null;
  motherboard: HardwareInfo;
  name: string | null;
  net_link_speed: [number, number] | null;
  disk_groups: string[];
  os_version: string | null;
  product: HardwareInfo;
  total_memory: number;
  total_swap: number;
};

type HistorySlice = {
  cpu: number[];
  mem: [number, number];
  net: [number, number];
  disks: number[];
  temps: (number | null)[];
  gpu: (number | null)[];
  gpu_mem: (number | null)[];
  timestamp: number;
};

type HistoryNormalized = {
  data: HistorySlice[];
  maxes: Record<'net' | 'disks' | 'temps', number>;
};
