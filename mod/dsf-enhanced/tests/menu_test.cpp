// The in-game menu without the game (src/menu_model.h): ini changes, the NR levels of
// tools/start-gra.ps1, the font against every text, and the menu drawn into a BMP.
//   menu_test [picture.bmp] [OptiScaler.ini to read the NR level of]
#include <cstdio>
#include <cstdlib>
#include <string>
#include <vector>

#include "../src/menu_model.h"

static int g_failures = 0;
static int g_checks = 0;

#define CHECK(cond)                                                          \
    do {                                                                     \
        ++g_checks;                                                          \
        if (!(cond)) {                                                       \
            ++g_failures;                                                    \
            std::printf("FAIL %s:%d: %s\n", __FILE__, __LINE__, #cond);      \
        }                                                                    \
    } while (0)

static void TestNumbers()
{
    CHECK(menu::FormatNumber(1.0) == "1");
    CHECK(menu::FormatNumber(1.3f) == "1.3");
    CHECK(menu::FormatNumber(0.15f) == "0.15");
    CHECK(menu::FormatNumber(0.25f) == "0.25");
    CHECK(menu::FormatNumber(2.0f) == "2");
    CHECK(menu::FormatNumber(0.0f) == "0");
    CHECK(menu::FormatNumber(-0.001) == "0");
    CHECK(menu::FormatNumber(1.85f) == "1.85");
}

static void TestIni()
{
    // CRLF stays CRLF; a value changes in its own section only; comments stay.
    std::string text = "[A]\r\n;X=9\r\nX=1\r\n\r\n[B]\r\nX=2\r\n";
    CHECK(menu::IniSet(&text, "A", "X", "5") == 1);
    CHECK(text == "[A]\r\n;X=9\r\nX=5\r\n\r\n[B]\r\nX=2\r\n");
    // Names without case, spaces around the key.
    text = "[PostFX]\r\n ao = 1\r\n";
    CHECK(menu::IniSet(&text, "postfx", "AO", "0") == 1);
    CHECK(text == "[PostFX]\r\n ao =0\r\n");
    std::string value;
    CHECK(menu::IniGet(text, "POSTFX", "Ao", &value) && value == "0");
    // A missing key goes after the section's last key, before its blank lines.
    text = "[A]\r\nX=1\r\n\r\n[B]\r\nY=2\r\n";
    CHECK(menu::IniSet(&text, "A", "Z", "7") == 0);
    CHECK(text == "[A]\r\nX=1\r\nZ=7\r\n\r\n[B]\r\nY=2\r\n");
    // In the last section, also without a line end at the end of the file.
    text = "[A]\r\nX=1\r\n[B]\r\nY=2";
    CHECK(menu::IniSet(&text, "B", "Z", "3") == 0);
    CHECK(text == "[A]\r\nX=1\r\n[B]\r\nY=2\r\nZ=3\r\n");
    // Both lines of a duplicate.
    text = "[A]\r\nX=1\r\nX=2\r\n";
    CHECK(menu::IniSet(&text, "A", "X", "4") == 2);
    CHECK(text == "[A]\r\nX=4\r\nX=4\r\n");
    // A missing section at the end; LF files stay LF.
    text = "[A]\nX=1\n";
    CHECK(menu::IniSet(&text, "Menu", "Key", "Insert") == 0);
    CHECK(text == "[A]\nX=1\n[Menu]\nKey=Insert\n");
    text = "";
    CHECK(menu::IniSet(&text, "A", "X", "1") == 0);
    CHECK(text == "[A]\nX=1\n");
    // A key of the same name in another section, and a longer key that starts with it, stay.
    text = "[A]\r\nXY=1\r\n[B]\r\nX=1\r\n";
    menu::IniSet(&text, "A", "X", "2");
    CHECK(text == "[A]\r\nXY=1\r\nX=2\r\n[B]\r\nX=1\r\n");
    CHECK(!menu::IniGet(text, "C", "X", &value));
}

static std::string NrSample(const char* enabled, const char* strength, const char* detail, const char* tone, const char* colour,
    const char* passes)
{
    return std::string("[Upscalers]\r\nEnabled=false\r\nMochizukiRenoPasses=9\r\n\r\n[DlssNr]\r\n; Enabled=comment\r\nEnabled=") + enabled +
        "\r\nRunBeforeSR=true\r\nMochizukiRenoLookMode=true\r\nMochizukiRenoLookStrength=" + strength + "\r\nMochizukiRenoLookDetail=" +
        detail + "\r\nMochizukiRenoLookTone=" + tone + "\r\nMochizukiRenoLookColour=" + colour + "\r\nMochizukiRenoLookHue=" + colour +
        "\r\nMochizukiRenoPasses=" + passes + "\r\n\r\n[FrameGen]\r\nEnabled=true\r\n";
}

static void TestNr()
{
    // start-gra.ps1's level 2 ("KLIMAT"), as it writes it.
    std::string text = NrSample("true", "1", "1.3", "0.25", "0.2", "1");
    CHECK(menu::NrLevelOf(text) == 2);
    CHECK(menu::NrLevelOf(NrSample("True", "1", "1.3", "0.25", "0.2", "1")) == 2);   // PowerShell's -ne has no case
    CHECK(menu::NrLevelOf(NrSample("true", "1", "1.3", "0.25", "0.2", "2")) == 4);
    CHECK(menu::NrLevelOf(NrSample("false", "1", "1.3", "0.25", "0.2", "2")) == 0);   // 0 is Enabled=false whatever the rest
    CHECK(menu::NrLevelOf(NrSample("true", "1", "1.2", "0.25", "0.2", "1")) == -1);
    CHECK(menu::NrLevelOf("[DlssNr]\r\nEnabled=true\r\n") == -2);
    for (int level = 0; level < menu::kNrLevelCount; ++level) {
        std::string changed = text;
        menu::NrApply(&changed, level);
        CHECK(menu::NrLevelOf(changed) == level);
        // Only [DlssNr] changes.
        std::string other;
        CHECK(menu::IniGet(changed, "Upscalers", "Enabled", &other) && other == "false");
        CHECK(menu::IniGet(changed, "Upscalers", "MochizukiRenoPasses", &other) && other == "9");
        CHECK(menu::IniGet(changed, "FrameGen", "Enabled", &other) && other == "true");
        CHECK(changed.find("; Enabled=comment") != std::string::npos);
        CHECK(changed.find("\n") == std::string::npos || changed.find("\r\n") != std::string::npos);
    }
    // Level 0 leaves the look values as they were; back to level 2 restores it exactly.
    std::string zero = text;
    menu::NrApply(&zero, 0);
    std::string detail;
    CHECK(menu::IniGet(zero, "DlssNr", "MochizukiRenoLookDetail", &detail) && detail == "1.3");
    menu::NrApply(&zero, 2);
    CHECK(zero == text);
    // The values of start-gra.ps1, key by key.
    const std::vector<menu::KeyValue> three = menu::NrValues(3);
    CHECK(three.size() == 8);
    CHECK(three[3].value == "1.8" && three[4].value == "0.35" && three[5].value == "0.2" && three[6].value == "0.2" && three[7].value == "1");
    const std::vector<menu::KeyValue> six = menu::NrValues(6);
    CHECK(six[2].value == "1.5" && six[3].value == "0.5" && six[7].value == "2");
    CHECK(menu::NrValues(0).size() == 1 && menu::NrValues(0)[0].value == "false");
    CHECK(menu::NrShort(text) == "S1 D1.3 T0.25 K0.2 P1");
    CHECK(menu::NrShort(zero).size() > 0);
    std::string off = text;
    menu::NrApply(&off, 0);
    CHECK(menu::NrShort(off).empty());
}

static void TestFont()
{
    const menu::Texts* languages[] = {&menu::kTextsPl, &menu::kTextsEn};
    for (const menu::Texts* t : languages) {
        for (const char* text : menu::AllStrings(*t)) {
            CHECK(text != nullptr);
            for (const char* c = text; c != nullptr && *c != '\0'; ++c) {
                if (overlay::GlyphRows(*c) == nullptr) {
                    std::printf("no glyph for '%c' in \"%s\"\n", *c, text);
                    CHECK(false);
                }
            }
        }
    }
    // What the menu writes around them: numbers, percents, arrows.
    for (const char* c = "0123456789.%<>-+ :/()=*"; *c != '\0'; ++c) {
        CHECK(overlay::GlyphRows(*c) != nullptr);
    }
    CHECK(overlay::GlyphRows('a') == overlay::GlyphRows('A'));
    CHECK(overlay::GlyphRows('~') == nullptr);
}

static bool WriteBmp(const char* path, const menu::Picture& p)
{
    FILE* file = std::fopen(path, "wb");
    if (file == nullptr) {
        return false;
    }
    const unsigned size = 54u + static_cast<unsigned>(p.width * p.height * 4);
    unsigned char header[54] = {'B', 'M'};
    auto put = [&](int at, unsigned value) {
        for (int i = 0; i < 4; ++i) {
            header[at + i] = static_cast<unsigned char>(value >> (8 * i));
        }
    };
    put(2, size);
    put(10, 54);
    put(14, 40);
    put(18, static_cast<unsigned>(p.width));
    put(22, static_cast<unsigned>(-p.height));   // top-down
    header[26] = 1;
    header[28] = 32;
    std::fwrite(header, 1, sizeof(header), file);
    std::fwrite(p.pixels.data(), 4, p.pixels.size(), file);
    return std::fclose(file) == 0;
}

static void TestPicture(const char* bmp)
{
    const menu::Texts& t = menu::kTextsPl;
    std::vector<menu::Line> lines;
    lines.push_back({std::string(t.title) + "   81 FPS", "", menu::kTitle, menu::kTitle});
    const char* values[menu::ROW_COUNT] = {"WL", "WL", "< 2 KLIMAT >", "WL", "WL  1.30", "WL  1.20", "WL  0.50", "WL  0.50", "WL  0.25",
        "WL  0.35", "WYL", "WL", "WL", "WL  0.90", "WL  25%", "WL", "< WYL >", "< WYL >", "WL", "ENTER", "ENTER"};
    for (int row = 0; row < menu::ROW_COUNT; ++row) {
        menu::Line line;
        line.left = t.row[row];
        line.right = values[row];
        line.right_colour = row == menu::ROW_SUN_RELIEF ? menu::kOff : menu::kOn;
        line.selected = row == menu::ROW_AO;
        line.gap_before = row == menu::ROW_POSTFX || row == menu::ROW_PREVIEW;
        lines.push_back(line);
    }
    menu::Line hint = {t.hint1, "", menu::kGrey, menu::kGrey};
    hint.gap_before = true;
    lines.push_back(hint);
    lines.push_back({t.hint2, "", menu::kGrey, menu::kGrey});
    const menu::Picture p = menu::Render(lines, 2);
    CHECK(p.width > 200 && p.width < 1400);
    CHECK(p.height > 200 && p.height < 1000);
    CHECK(p.pixels.size() == static_cast<size_t>(p.width) * p.height);
    int on = 0, off = 0, bar = 0;
    for (std::uint32_t px : p.pixels) {
        on += px == menu::kOn;
        off += px == menu::kOff;
        bar += px == menu::kSelectedBar;
    }
    CHECK(on > 500 && off > 10 && bar > 1000);
    CHECK(p.pixels[0] == menu::kBorder);
    std::printf("menu %dx%d at scale 2\n", p.width, p.height);
    if (bmp != nullptr) {
        CHECK(WriteBmp(bmp, p));
        std::printf("picture: %s\n", bmp);
    }
}

int main(int argc, char** argv)
{
    TestNumbers();
    TestIni();
    TestNr();
    TestFont();
    TestPicture(argc > 1 ? argv[1] : nullptr);
    if (argc > 2) {
        FILE* file = std::fopen(argv[2], "rb");
        std::string text;
        char buffer[4096];
        size_t n = 0;
        while (file != nullptr && (n = std::fread(buffer, 1, sizeof(buffer), file)) > 0) {
            text.append(buffer, n);
        }
        if (file != nullptr) {
            std::fclose(file);
        }
        const int level = menu::NrLevelOf(text);
        std::printf("%s: NR level %d (%s)\n", argv[2], level, level >= 0 ? menu::kTextsPl.nr[level] : "wlasne albo brak");
    }
    std::printf("menu_test: %d checks, %d failed\n", g_checks, g_failures);
    return g_failures == 0 ? 0 : 1;
}
