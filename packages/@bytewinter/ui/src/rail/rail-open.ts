import { grain } from '@grainular/grains';

/** Whether the rail shows its labels. Kept for as long as the app runs. */
export const railOpen = grain(false);
