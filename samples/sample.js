// header comment for the JS sample
const { readFile } = require("node:fs/promises");

const MAX_RETRIES = 3;
const TABLE = { a: 1, b: 2 };

// a top-level function with a nested function that disappears
function abc(a) {
  function helper(x) {
    return x * 2;
  }
  return helper(a) + 1;
}

// arrow function with a block body -> {}
const run = async (path) => {
  const data = await readFile(path, "utf8");
  return data.trim();
};

// arrow function with an expression body -> untouched
const double = (n) => n * 2;

// object literal with a shorthand method
const api = {
  name: "x",
  greet() {
    return "hi";
  },
};

class Foo {
  #count = 0;

  bar() {
    this.#count += 1;
    return this.#count;
  }

  *gen() {
    yield 1;
  }
}

module.exports = { abc, Foo };
