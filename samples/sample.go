// header comment for the Go sample
package main

import (
	"fmt"
	"strings"
)

// MaxRetries is a const initializer that must be preserved
const MaxRetries int = 3

// Shape is a struct definition that must be kept whole
type Shape struct {
	Name string
	Area float64
}

// Greeter is an interface; its method specs have no body
type Greeter interface {
	Greet(name string) string
}

// abc is a top-level function with a nested func literal
func abc(a int) int {
	helper := func(x int) int {
		return x * 2
	}
	y := helper(a) + 1
	return y
}

// Greet is a method on Shape; its body is emptied
func (s Shape) Greet(name string) string {
	return fmt.Sprintf("%s says hi to %s", s.Name, strings.ToUpper(name))
}

func main() {
	s := Shape{Name: "circle", Area: 3.14}
	fmt.Println(abc(MaxRetries), s.Greet("world"))
}
