from pwn import xor

input = bytes.fromhex(b'73626960647f6b206821204f21254f7d694f7624662065622127234f726927756d')

key = input[0] ^ ord('c')

print(xor(input, key))
