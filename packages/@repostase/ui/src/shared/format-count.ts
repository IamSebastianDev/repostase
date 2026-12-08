const compact = new Intl.NumberFormat('en', { notation: 'compact', maximumFractionDigits: 1 });

/** Formats a count briefly, such as "8.2K" or "1.2M". */
export const formatCount = (count: number) => compact.format(count);
