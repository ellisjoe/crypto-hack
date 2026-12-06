from pwn import xor

input = bytes.fromhex(b'0e0b213f26041e480b26217f27342e175d0e070a3c5b103e2526217f27342e175d0e077e263451150104')
actual = b'crypto{'

print(xor(input[:len(actual)], actual))

key = b'myXORkey'
print(xor(input, key))
