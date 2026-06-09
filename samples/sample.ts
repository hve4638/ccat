// header comment for the TS sample
import { readFile } from "node:fs/promises";

const MAX_RETRIES: number = 3;
const TABLE = { a: 1, b: 2 };

// an interface should be kept whole
interface Shape {
  area(): number;
  name: string;
}

// does a thing, nested function disappears with the parent body
function abc(a: number): number {
  function helper(x: number): number {
    return x * 2;
  }
  const y = helper(a) + 1;
  return y;
}

// arrow function with a block body -> {}
const run = async (path: string): Promise<string> => {
  const data = await readFile(path, "utf8");
  return data.trim();
};

// arrow function with an expression body -> left untouched
const double = (n: number): number => n * 2;

class Foo {
  private count: number = 0;

  bar(): number {
    this.count += 1;
    return this.count;
  }

  *gen(): Generator<number> {
    yield 1;
    yield 2;
  }
}
