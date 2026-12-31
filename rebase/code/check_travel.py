"""Test of travel.py without administrator rights and without a recording: the debugger's answers are made up, in the form that WinDbg 1.2612 writes."""
import travel

ANSWER = """@$cursession.TTD.Memory(0x192beda4,0x192beda8,"w").Take(200).Select(m => new {When=m.TimeStart.ToDisplayString()})
    [0x0]
        When             : 1F4:1A2
        Ip               : 0x8c1234
        Place            : 0x192beda4
        Size             : 0x4
        Value            : 0x448b5e9d
    [0x1]
        When             : 1F5:9
        Ip               : 0x77d17000
        Place            : 0x192beda4
        Size             : 0x4
        Value            : 0x7"""
got = travel.rows(ANSWER); print(got); assert [travel.number(r["Ip"]) for r in got] == [0x8C1234, 0x77D17000] and got[0]["When"] == "1F4:1A2" and travel.number(got[1]["Value"]) == 7 and travel.number("nothing") is None and not travel.rows("")
for a, why in ((["wrote", "nobody", "0x1000"], ("no recording nobody", "WinDbg is not installed")), (["function", "nobody"], ("no copy nobody",)), (["wrote", "nobody", "this+0x4"], ("only known in the recording",))):
    try: travel.main(a); assert False, f"{a}: a mistake must be reported"
    except ValueError as e: print(e); assert any(w in str(e) for w in why), e
print("OK")
