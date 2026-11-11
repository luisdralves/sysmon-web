import { atom } from 'jotai';
import type { RefObject } from 'react';

export const highFpsAtom = atom(true);
export const siAtom = atom(false);
export const historyAtom = atom<RefObject<HistoryNormalized>>({ current: null! });
