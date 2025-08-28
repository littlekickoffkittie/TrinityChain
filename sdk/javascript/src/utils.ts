/**
 * A utility function to delay execution for a specified number of milliseconds.
 * @param ms The number of milliseconds to wait.
 * @returns A promise that resolves after the specified delay.
 */
export const delay = (ms: number): Promise<void> => new Promise(res => setTimeout(res, ms));

/**
 * A utility function to generate a random ID.
 * @param length The length of the ID to generate.
 * @returns A random string of the specified length.
 */
export const generateRandomId = (length: number = 8): string => {
    return Math.random().toString(36).substring(2, 2 + length);
};
