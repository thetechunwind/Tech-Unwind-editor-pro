with open('whisper_transcribe.py', 'r', encoding='utf-8') as f:
    text = f.read()

bad = '''def chunks_to_srt(chunks):
    blocks = []
    for idx, c in enumerate(chunks):
        st = format_srt_time(c['start'])
        en = format_srt_time(c['start'] + c['dur'])
        blocks.append(f"{idx+1}\n{st} --> {en}\n{c['text']}")
    return '\n\n'.join(blocks)'''

# Let's inspect where chunks_to_srt is
idx1 = text.find('def chunks_to_srt')
idx2 = text.find('def main()')
good = """def chunks_to_srt(chunks):
    blocks = []
    for idx, c in enumerate(chunks):
        st = format_srt_time(c['start'])
        en = format_srt_time(c['start'] + c['dur'])
        blocks.append(str(idx + 1) + "\\n" + st + " --> " + en + "\\n" + str(c['text']))
    return "\\n\\n".join(blocks)

"""
text = text[:idx1] + good + text[idx2:]
with open('whisper_transcribe.py', 'w', encoding='utf-8') as f:
    f.write(text)
print("Updated whisper_transcribe.py")

