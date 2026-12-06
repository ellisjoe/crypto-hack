KEY1  = bytes.fromhex(b'a6c8b6733c9b22de7bc0253266a3867df55acde8635e19c73313')
KEY2_KEY1 = bytes.fromhex(b'37dcb292030faa90d07eec17e3b1c6d8daf94c35d4c9191a5e1e')
KEY2_KEY3 = bytes.fromhex(b'c1545756687e7573db23aa1c3452a098b71a7fbf0fddddde5fc1')
FLAG_KEY1_KEY3_KEY2 = bytes.fromhex(b'04ee9855208a2cd59091d04767ae47963170d1660df7f56f5faf')

def xor(left, right):
    return bytes(l ^ r for l, r in zip(left, right))

KEY2 = xor(KEY1, KEY2_KEY1)
KEY3 = xor(KEY2, KEY2_KEY3)

FLAG = xor(xor(FLAG_KEY1_KEY3_KEY2, KEY2_KEY1), KEY3)

print(FLAG)
