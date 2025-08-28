package main

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
)

// ToJSON converts a struct to a JSON string.
func ToJSON(v interface{}) (string, error) {
	bytes, err := json.Marshal(v)
	if err != nil {
		return "", err
	}
	return string(bytes), nil
}

// Hash generates a SHA-256 hash of a string.
func Hash(s string) string {
	hasher := sha256.New()
	hasher.Write([]byte(s))
	return hex.EncodeToString(hasher.Sum(nil))
}
