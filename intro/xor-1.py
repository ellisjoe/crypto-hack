input = b"label"
print("".join(chr(o ^ 13) for o in list(input)))
