/** The server enforces the same limits. It counts characters, not UTF-16 units. */
export function lengthError(text: string, max: number): string | undefined {
  const excess = Array.from(text.trim()).length - max;
  return excess > 0
    ? $localize`:@@textField.tooLong:The text is too long. Characters to remove: ${excess}:excess:.`
    : undefined;
}
