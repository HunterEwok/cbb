// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package strict

import (
	"bytes"
	"errors"
	"fmt"
	"strconv"
)

// CheckCanonical checks that b is a signed body in the strict form and in
// its canonical form (docs/protocol.md, Conventions, "Signed bodies"): no
// whitespace outside strings, the members of every object in bytewise order
// of their names, and in strings only the escapes \", \\ and \u00XX, in
// lower-case hex, for a character below U+0020. Each name in required must be
// a member of the object.
func CheckCanonical(b []byte, required ...string) error {
	if err := Check(b, required...); err != nil {
		return err
	}
	c := canonChecker{b: b}
	if err := c.value(); err != nil {
		return fmt.Errorf("a signed body is not in its canonical form: %w", err)
	}
	if c.i != len(b) {
		return errors.New("a signed body is not in its canonical form: it has more after its object")
	}
	return nil
}

// canonChecker walks a body that Check has already taken, so it only
// looks at what the canonical form adds.
type canonChecker struct {
	b []byte
	i int
}

func (c *canonChecker) value() error {
	if c.i >= len(c.b) {
		return errors.New("it ends early")
	}
	switch c.b[c.i] {
	case '{':
		return c.object()
	case '[':
		return c.array()
	case '"':
		_, err := c.str()
		return err
	case 't':
		c.i += len("true")
	case 'f':
		c.i += len("false")
	case '-', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9':
		c.i++
		for c.i < len(c.b) && c.b[c.i] >= '0' && c.b[c.i] <= '9' {
			c.i++
		}
	default:
		return fmt.Errorf("whitespace or %q where a value starts", c.b[c.i])
	}
	return nil
}

func (c *canonChecker) object() error {
	c.i++ // {
	if c.i < len(c.b) && c.b[c.i] == '}' {
		c.i++
		return nil
	}
	var last []byte
	for first := true; ; first = false {
		if c.i >= len(c.b) || c.b[c.i] != '"' {
			return errors.New("whitespace before a member name")
		}
		name, err := c.str()
		if err != nil {
			return err
		}
		if !first && bytes.Compare(last, name) >= 0 {
			return fmt.Errorf("the member %s is out of order", name)
		}
		last = name
		if c.i >= len(c.b) || c.b[c.i] != ':' {
			return errors.New("whitespace after a member name")
		}
		c.i++
		if err := c.value(); err != nil {
			return err
		}
		if c.i >= len(c.b) {
			return errors.New("it ends early")
		}
		switch c.b[c.i] {
		case ',':
			c.i++
		case '}':
			c.i++
			return nil
		default:
			return errors.New("whitespace in an object")
		}
	}
}

func (c *canonChecker) array() error {
	c.i++ // [
	if c.i < len(c.b) && c.b[c.i] == ']' {
		c.i++
		return nil
	}
	for {
		if err := c.value(); err != nil {
			return err
		}
		if c.i >= len(c.b) {
			return errors.New("it ends early")
		}
		switch c.b[c.i] {
		case ',':
			c.i++
		case ']':
			c.i++
			return nil
		default:
			return errors.New("whitespace in an array")
		}
	}
}

// str reads a string at c.i and returns its raw bytes between the quotes.
func (c *canonChecker) str() ([]byte, error) {
	c.i++ // "
	start := c.i
	for c.i < len(c.b) {
		switch ch := c.b[c.i]; ch {
		case '"':
			s := c.b[start:c.i]
			c.i++
			return s, nil
		case '\\':
			if c.i+1 >= len(c.b) {
				return nil, errors.New("it ends early")
			}
			switch c.b[c.i+1] {
			case '"', '\\':
				c.i += 2
			case 'u':
				if c.i+6 > len(c.b) {
					return nil, errors.New("it ends early")
				}
				h := string(c.b[c.i+2 : c.i+6])
				v, err := strconv.ParseUint(h, 16, 16)
				if err != nil || v >= 0x20 || h != fmt.Sprintf("%04x", v) {
					return nil, errors.New("a string has an escape the canonical form writes otherwise")
				}
				c.i += 6
			default:
				return nil, errors.New("a string has an escape the canonical form writes otherwise")
			}
		default:
			c.i++
		}
	}
	return nil, errors.New("it ends early")
}

// canonReader reads a body that Check has taken and writes it again in
// the canonical form.
type canonReader struct {
	b []byte
	i int
}
