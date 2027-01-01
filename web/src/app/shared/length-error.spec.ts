import { lengthError } from './length-error';

const tooLong = (excess: number) => `The text is too long. Characters to remove: ${excess}.`;

describe('lengthError', () => {
  it('allows exactly the maximum and reports one character too many', () => {
    expect(lengthError('abcde', 5)).toBeUndefined();
    expect(lengthError('abcdef', 5)).toBe(tooLong(1));
  });

  it('counts an emoji as one character, not two UTF-16 units', () => {
    expect(lengthError('😀'.repeat(5), 5)).toBeUndefined();
    expect(lengthError('😀'.repeat(7), 5)).toBe(tooLong(2));
  });

  it('ignores surrounding whitespace but counts whitespace inside the text', () => {
    expect(lengthError(' \n\tabcde\t\n ', 5)).toBeUndefined();
    expect(lengthError('  ab   cd  ', 5)).toBe(tooLong(2));
  });
});
