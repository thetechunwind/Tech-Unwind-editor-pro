with open('whisper_transcribe.py', 'r', encoding='utf-8') as f:
    lines = f.readlines()

new_lines = []
for line in lines:
    if "re.sub(r'[*.,!?:;" in line:
        # replace with isalnum
        if "w['word']" in line:
            new_lines.append("        norm = ''.join(ch for ch in w['word'] if ch.isalnum()).lower()\n")
        elif "cleaned_words[-1]['word']" in line:
            new_lines.append("            prev1 = ''.join(ch for ch in cleaned_words[-1]['word'] if ch.isalnum()).lower()\n")
        elif "cleaned_words[-2]['word']" in line:
            new_lines.append("            prev2 = ''.join(ch for ch in cleaned_words[-2]['word'] if ch.isalnum()).lower()\n")
        elif "raw)" in line:
            new_lines.append("        norm = ''.join(ch for ch in raw if ch.isalnum()).lower()\n")
        elif "cleaned[-1]['text']" in line and "prev_norm" in line:
            new_lines.append("            prev_norm = ''.join(ch for ch in cleaned[-1]['text'] if ch.isalnum()).lower()\n")
        elif "cleaned[-1]['text']" in line:
            new_lines.append("            prev1 = ''.join(ch for ch in cleaned[-1]['text'] if ch.isalnum()).lower()\n")
        elif "cleaned[-2]['text']" in line:
            new_lines.append("            prev2 = ''.join(ch for ch in cleaned[-2]['text'] if ch.isalnum()).lower()\n")
        elif "cleaned[-3]['text']" in line:
            new_lines.append("            prev3 = ''.join(ch for ch in cleaned[-3]['text'] if ch.isalnum()).lower()\n")
        elif "cleaned[-4]['text']" in line:
            new_lines.append("            prev4 = ''.join(ch for ch in cleaned[-4]['text'] if ch.isalnum()).lower()\n")
        elif "cleaned[-5]['text']" in line:
            new_lines.append("            prev5 = ''.join(ch for ch in cleaned[-5]['text'] if ch.isalnum()).lower()\n")
        elif "last_norm" in line:
            new_lines.append("        last_norm = ''.join(ch for ch in cleaned[-1]['text'] if ch.isalnum()).lower()\n")
        else:
            new_lines.append(line)
    else:
        new_lines.append(line)

with open('whisper_transcribe.py', 'w', encoding='utf-8') as f:
    f.writelines(new_lines)

print("whisper_transcribe.py rewritten cleanly.")

