// The in-game menu (menu.inl) without D3D: its texts in two languages, the NR levels of
// tools/start-gra.ps1, changing keys in an ini file's text, and the menu drawn into a picture
// (tests/menu_test.cpp checks all of it).
#pragma once

#include <cstdint>
#include <cstdio>
#include <cstring>
#include <iterator>
#include <string>
#include <utility>
#include <vector>

#include "overlay_font.h"

namespace menu {

// ---------------------------------------------------------------------------------------
// The rows, in their order on screen.

enum RowId : int
{
    ROW_ALL = 0,       // everything off, and back as it was
    ROW_AA,            // FSR (or DLAA) with the NR behind it
    ROW_NR,            // the NR level in OptiScaler.ini: Enter restarts the helper
    ROW_POSTFX,
    ROW_AO,
    ROW_RELIEF,
    ROW_GI,
    ROW_SSR,
    ROW_SHAFTS,
    ROW_CONTACT,
    ROW_SUN_RELIEF,
    ROW_WINDOWS,
    ROW_TEXTURES,
    ROW_GRAIN,
    ROW_SHARPEN,
    ROW_TONEMAP,       // only when [ToneMap] Enable=1
    ROW_PREVIEW,       // the helper's debug views
    ROW_SOLO,          // one effect alone
    ROW_STATUS,        // the on-screen status (for screenshots), shown while the menu is closed
    ROW_SAVE,
    ROW_UNDO,
    ROW_COUNT,
};

// SOLO's choices (postfx.inl, g_postfx_solo).
constexpr int kSoloCount = 7;     // none, AO, relief, GI, SSR, shafts, contact
constexpr int kPreviewCount = 8;  // kPfxDebugNames
constexpr int kNrLevelCount = 7;

struct Texts
{
    const char* title;
    const char* fps;
    const char* on;
    const char* off;
    const char* hint1;
    const char* hint2;
    const char* apply;         // NR: a level chosen, not yet applied
    const char* restarting;
    const char* restart_failed;
    const char* saved;
    const char* save_failed;
    const char* undone;
    const char* unavailable;
    const char* custom;        // NR values of no level
    const char* no_file;       // no OptiScaler.ini beside the helper
    const char* no_sun;        // a helper without the sun
    const char* run;           // Enter on SAVE and UNDO
    const char* row[ROW_COUNT];
    const char* short_row[ROW_COUNT];   // the on-screen status; nullptr: not in it
    const char* nr[kNrLevelCount];
    const char* preview[kPreviewCount];
    const char* solo[kSoloCount];
};

inline const Texts kTextsPl = {
    "DSF ENHANCED - EFEKTY",
    "FPS",
    "WL",
    "WYL",
    "GORA/DOL WYBOR   LEWO/PRAWO SILA",
    "ENTER WL/WYL   INSERT ZAMKNIJ",
    "ENTER = ZASTOSUJ",
    "RESTART HELPERA...",
    "BLAD RESTARTU",
    "ZAPISANO",
    "BLAD ZAPISU",
    "PRZYWROCONO",
    "NIEDOSTEPNE",
    "WLASNE",
    "BRAK OPTISCALER.INI",
    "BRAK SLONCA",
    "ENTER",
    {"WSZYSTKO", "FSR + NR", "SILA NR (DLSS)", "POST-FX", "AO (CIENIE OTOCZENIA)", "RELIEF (WYPUKLOSC)", "GI (ODBITE SWIATLO)",
        "SSR (ODBICIA)", "SMUGI SLONCA", "CIENIE KONTAKTOWE", "SLONCE W AO I RELIEFIE", "OKNA 3D", "TEKSTURY HD", "USUWANIE ZIARNA", "WYOSTRZANIE", "TONE MAP", "PODGLAD",
        "SOLO (TYLKO JEDEN EFEKT)", "NAPIS NA EKRANIE (DEBUG)", "ZAPISZ DO INI", "COFNIJ ZMIANY"},
    {nullptr, "FSR+NR", "NR", "POST-FX", "AO", "RELIEF", "GI", "SSR", "SMUGI", "CIENIE K.", "SLONCE AO", "OKNA 3D", "TEKSTURY", "BEZ ZIARNA", "WYOSTRZ.", "TONE MAP",
        "PODGLAD", "SOLO", nullptr, nullptr, nullptr},
    {"0 BEZ NR (SAM FSR)", "1 KLIMAT LEKKI", "2 KLIMAT", "3 KLIMAT MOCNY", "4 KLIMAT X2", "5 MOCNY", "6 BARDZO MOCNY"},
    {"WYL", "AO", "GI", "SSR", "NORMALNE", "GLEBIA", "SMUGI", "CIENIE KONT."},
    {"WYL", "AO", "RELIEF", "GI", "SSR", "SMUGI", "CIENIE KONT."},
};

inline const Texts kTextsEn = {
    "DSF ENHANCED - EFFECTS",
    "FPS",
    "ON",
    "OFF",
    "UP/DOWN SELECT   LEFT/RIGHT STRENGTH",
    "ENTER ON/OFF   INSERT CLOSE",
    "ENTER = APPLY",
    "RESTARTING HELPER...",
    "RESTART FAILED",
    "SAVED",
    "SAVE FAILED",
    "RESTORED",
    "UNAVAILABLE",
    "CUSTOM",
    "NO OPTISCALER.INI",
    "NO SUN",
    "ENTER",
    {"EVERYTHING", "FSR + NR", "NR STRENGTH (DLSS)", "POST-FX", "AO (AMBIENT OCCLUSION)", "RELIEF", "GI (BOUNCED LIGHT)", "SSR (REFLECTIONS)",
        "SUN SHAFTS", "CONTACT SHADOWS", "GAME SUN FOR AO/RELIEF", "3D WINDOWS", "HD TEXTURES", "GRAIN REMOVAL", "SHARPENING", "TONE MAP", "PREVIEW", "SOLO (ONE EFFECT ONLY)",
        "ON-SCREEN STATUS (DEBUG)", "SAVE TO INI", "UNDO CHANGES"},
    {nullptr, "FSR+NR", "NR", "POST-FX", "AO", "RELIEF", "GI", "SSR", "SHAFTS", "CONTACT", "SUN AO", "WINDOWS", "TEXTURES", "NO GRAIN", "SHARPEN", "TONE MAP",
        "PREVIEW", "SOLO", nullptr, nullptr, nullptr},
    {"0 NO NR (FSR ONLY)", "1 MOOD LIGHT", "2 MOOD", "3 MOOD STRONG", "4 MOOD X2", "5 STRONG", "6 VERY STRONG"},
    {"OFF", "AO", "GI", "SSR", "NORMALS", "DEPTH", "SHAFTS", "CONTACT"},
    {"OFF", "AO", "RELIEF", "GI", "SSR", "SHAFTS", "CONTACT"},
};

inline const Texts& TextsFor(bool polish)
{
    return polish ? kTextsPl : kTextsEn;
}

// Every fixed string of a language (the font test).
inline std::vector<const char*> AllStrings(const Texts& t)
{
    std::vector<const char*> all = {t.title, t.fps, t.on, t.off, t.hint1, t.hint2, t.apply, t.restarting, t.restart_failed, t.saved,
        t.save_failed, t.undone, t.unavailable, t.custom, t.no_file, t.no_sun, t.run};
    all.insert(all.end(), std::begin(t.row), std::end(t.row));
    for (const char* text : t.short_row) {
        if (text != nullptr) {
            all.push_back(text);
        }
    }
    all.insert(all.end(), std::begin(t.nr), std::end(t.nr));
    all.insert(all.end(), std::begin(t.preview), std::end(t.preview));
    all.insert(all.end(), std::begin(t.solo), std::end(t.solo));
    return all;
}

// ---------------------------------------------------------------------------------------
// The NR levels: tools/start-gra.ps1's, value for value. Level 0 only sets Enabled=false.

struct NrLevel
{
    bool enabled;
    float strength;
    float detail;
    float tone;
    float colour;   // LookColour and LookHue
    int passes;
};

inline const NrLevel kNrLevels[kNrLevelCount] = {
    {false, 1.0f, 1.0f, 1.0f, 1.0f, 1},
    {true, 1.0f, 0.9f, 0.15f, 0.1f, 1},
    {true, 1.0f, 1.3f, 0.25f, 0.2f, 1},
    {true, 1.0f, 1.8f, 0.35f, 0.2f, 1},
    {true, 1.0f, 1.3f, 0.25f, 0.2f, 2},
    {true, 2.0f, 1.0f, 1.0f, 1.0f, 1},
    {true, 1.5f, 0.5f, 1.0f, 1.0f, 2},
};

constexpr const char* kNrSection = "DlssNr";
constexpr const char* kNrKeys[] = {"Enabled", "MochizukiRenoLookMode", "MochizukiRenoLookStrength", "MochizukiRenoLookDetail",
    "MochizukiRenoLookTone", "MochizukiRenoLookColour", "MochizukiRenoLookHue", "MochizukiRenoPasses"};

// As PowerShell's ToString('0.##'): two decimals at most, no trailing zeros.
inline std::string FormatNumber(double value)
{
    char text[32] = {};
    std::snprintf(text, sizeof(text), "%.2f", value);
    std::string s = text;
    while (!s.empty() && s.back() == '0') {
        s.pop_back();
    }
    if (!s.empty() && s.back() == '.') {
        s.pop_back();
    }
    return s == "-0" ? "0" : s;
}

struct KeyValue
{
    const char* key;
    std::string value;
};

// The keys a level writes (Get-Values in tools/start-gra.ps1).
inline std::vector<KeyValue> NrValues(int level)
{
    const NrLevel& l = kNrLevels[level];
    std::vector<KeyValue> values = {{"Enabled", l.enabled ? "true" : "false"}};
    if (l.enabled) {
        values.push_back({"MochizukiRenoLookMode", "true"});
        values.push_back({"MochizukiRenoLookStrength", FormatNumber(l.strength)});
        values.push_back({"MochizukiRenoLookDetail", FormatNumber(l.detail)});
        values.push_back({"MochizukiRenoLookTone", FormatNumber(l.tone)});
        values.push_back({"MochizukiRenoLookColour", FormatNumber(l.colour)});
        values.push_back({"MochizukiRenoLookHue", FormatNumber(l.colour)});
        values.push_back({"MochizukiRenoPasses", FormatNumber(l.passes)});
    }
    return values;
}

// ---------------------------------------------------------------------------------------
// Ini text: [section] lines and key=value lines; ';' and '#' lines are comments. Names compare
// without case, as GetPrivateProfileString does. The line ends stay as they are.

inline bool SameText(const std::string& a, const char* b)
{
    return _stricmp(a.c_str(), b) == 0;
}

inline std::string Trim(const std::string& s)
{
    size_t begin = 0;
    size_t end = s.size();
    while (begin < end && (s[begin] == ' ' || s[begin] == '\t')) {
        ++begin;
    }
    while (end > begin && (s[end - 1] == ' ' || s[end - 1] == '\t' || s[end - 1] == '\r')) {
        --end;
    }
    return s.substr(begin, end - begin);
}

struct IniLine
{
    size_t begin;       // first character
    size_t end;         // the end of the text, before "\r\n" or "\n"
    size_t next;        // the next line's begin
};

inline std::vector<IniLine> SplitLines(const std::string& text)
{
    std::vector<IniLine> lines;
    size_t at = 0;
    while (at < text.size()) {
        size_t newline = text.find('\n', at);
        const size_t next = newline == std::string::npos ? text.size() : newline + 1;
        size_t end = newline == std::string::npos ? text.size() : newline;
        if (end > at && text[end - 1] == '\r') {
            --end;
        }
        lines.push_back({at, end, next});
        at = next;
    }
    return lines;
}

// A [section] line: its name; otherwise "".
inline bool SectionOf(const std::string& line, std::string* name)
{
    const std::string t = Trim(line);
    if (t.size() < 2 || t[0] != '[') {
        return false;
    }
    const size_t close = t.find(']');
    if (close == std::string::npos) {
        return false;
    }
    *name = Trim(t.substr(1, close - 1));
    return true;
}

// A key=value line: where the value starts in the line.
inline bool KeyOf(const std::string& line, const char* key, size_t* value_at)
{
    const std::string t = Trim(line);
    if (t.empty() || t[0] == ';' || t[0] == '#' || t[0] == '[') {
        return false;
    }
    const size_t equals = line.find('=');
    if (equals == std::string::npos || !SameText(Trim(line.substr(0, equals)), key)) {
        return false;
    }
    *value_at = equals + 1;
    return true;
}

// The first value of key in section, trimmed (what GetPrivateProfileString reads).
inline bool IniGet(const std::string& text, const char* section, const char* key, std::string* value)
{
    bool inside = false;
    for (const IniLine& l : SplitLines(text)) {
        const std::string line = text.substr(l.begin, l.end - l.begin);
        std::string name;
        if (SectionOf(line, &name)) {
            inside = SameText(name, section);
            continue;
        }
        size_t at = 0;
        if (inside && KeyOf(line, key, &at)) {
            *value = Trim(line.substr(at));
            return true;
        }
    }
    return false;
}

// Sets key in section to value: every line of it in the section (a duplicate too). Without one, a
// new line after the section's last key; without the section, a new section at the end. Returns
// how many lines were changed (0 when a line was added).
inline int IniSet(std::string* text, const char* section, const char* key, const std::string& value)
{
    const std::string eol = text->find("\r\n") != std::string::npos ? "\r\n" : "\n";
    const std::vector<IniLine> lines = SplitLines(*text);
    bool inside = false;
    bool found_section = false;
    size_t insert_at = std::string::npos;   // after the section's last non-blank line
    std::vector<std::pair<size_t, size_t>> values;   // [begin, end) of each value to replace
    for (const IniLine& l : lines) {
        const std::string line = text->substr(l.begin, l.end - l.begin);
        std::string name;
        if (SectionOf(line, &name)) {
            inside = SameText(name, section);
            if (inside) {
                found_section = true;
                insert_at = l.next;
            }
            continue;
        }
        if (!inside) {
            continue;
        }
        if (!Trim(line).empty()) {
            insert_at = l.next;
        }
        size_t at = 0;
        if (KeyOf(line, key, &at)) {
            values.push_back({l.begin + at, l.end});
        }
    }
    if (!values.empty()) {
        for (auto it = values.rbegin(); it != values.rend(); ++it) {
            text->replace(it->first, it->second - it->first, value);
        }
        return static_cast<int>(values.size());
    }
    const std::string entry = std::string(key) + "=" + value + eol;
    if (found_section) {
        // A section ending the file without a line end gets one first.
        if (insert_at == text->size() && !text->empty() && text->back() != '\n') {
            text->append(eol);
            insert_at = text->size();
        }
        text->insert(insert_at, entry);
        return 0;
    }
    if (!text->empty() && text->back() != '\n') {
        text->append(eol);
    }
    text->append("[" + std::string(section) + "]" + eol + entry);
    return 0;
}

// The NR values in short, for the on-screen status: "S1 D0.2 T0.4 K1 P3" (strength, detail, tone,
// colour, passes), "" when NR is off or a key is missing.
inline std::string NrShort(const std::string& text)
{
    std::string enabled, strength, detail, tone, colour, passes;
    if (!IniGet(text, kNrSection, "Enabled", &enabled) || SameText(enabled, "false") ||
        !IniGet(text, kNrSection, "MochizukiRenoLookStrength", &strength) || !IniGet(text, kNrSection, "MochizukiRenoLookDetail", &detail) ||
        !IniGet(text, kNrSection, "MochizukiRenoLookTone", &tone) || !IniGet(text, kNrSection, "MochizukiRenoLookColour", &colour) ||
        !IniGet(text, kNrSection, "MochizukiRenoPasses", &passes)) {
        return "";
    }
    return "S" + strength + " D" + detail + " T" + tone + " K" + colour + " P" + passes;
}

// The level the [DlssNr] values make, as start-gra.ps1 tells it (values compared without case):
// -1 for values of no level, -2 when a key is missing.
inline int NrLevelOf(const std::string& text)
{
    std::string now[sizeof(kNrKeys) / sizeof(kNrKeys[0])];
    for (size_t i = 0; i < sizeof(kNrKeys) / sizeof(kNrKeys[0]); ++i) {
        if (!IniGet(text, kNrSection, kNrKeys[i], &now[i])) {
            return -2;
        }
    }
    for (int level = 0; level < kNrLevelCount; ++level) {
        bool same = true;
        for (const KeyValue& kv : NrValues(level)) {
            for (size_t i = 0; i < sizeof(kNrKeys) / sizeof(kNrKeys[0]); ++i) {
                if (std::strcmp(kv.key, kNrKeys[i]) == 0 && !SameText(now[i], kv.value.c_str())) {
                    same = false;
                }
            }
        }
        if (same) {
            return level;
        }
    }
    return -1;
}

inline void NrApply(std::string* text, int level)
{
    for (const KeyValue& kv : NrValues(level)) {
        IniSet(text, kNrSection, kv.key, kv.value);
    }
}

// ---------------------------------------------------------------------------------------
// The picture: lines of text, a label on the left and its value in a column on the right.

constexpr std::uint32_t kBackground = 0xFF15120E;
constexpr std::uint32_t kBorder = 0xFF7A5A34;
constexpr std::uint32_t kSelectedBar = 0xFF3C2F1C;
constexpr std::uint32_t kTitle = 0xFFF0C878;
constexpr std::uint32_t kOn = 0xFF84E07C;
constexpr std::uint32_t kOff = 0xFFE87062;
constexpr std::uint32_t kGrey = 0xFF8C8478;
constexpr std::uint32_t kWhite = 0xFFECE6DA;
constexpr std::uint32_t kYellow = 0xFFFFD84A;

struct Line
{
    std::string left;
    std::string right;
    std::uint32_t left_colour = kWhite;
    std::uint32_t right_colour = kWhite;
    bool selected = false;
    bool gap_before = false;   // a little space above (groups)
};

struct Picture
{
    int width = 0;
    int height = 0;
    std::vector<std::uint32_t> pixels;   // A8R8G8B8, rows top to bottom
};

inline int TextWidth(const std::string& text, int scale)
{
    return text.empty() ? 0 : static_cast<int>(text.size()) * 6 * scale - scale;
}

inline void FillRect(Picture* p, int x0, int y0, int x1, int y1, std::uint32_t colour)
{
    x0 = x0 < 0 ? 0 : x0;
    y0 = y0 < 0 ? 0 : y0;
    x1 = x1 > p->width ? p->width : x1;
    y1 = y1 > p->height ? p->height : y1;
    for (int y = y0; y < y1; ++y) {
        for (int x = x0; x < x1; ++x) {
            p->pixels[static_cast<size_t>(y) * p->width + x] = colour;
        }
    }
}

inline void DrawText(Picture* p, const std::string& text, int x, int y, int scale, std::uint32_t colour)
{
    for (size_t i = 0; i < text.size(); ++i) {
        const std::uint8_t* rows = overlay::GlyphRows(text[i]);
        const int left = x + static_cast<int>(i) * 6 * scale;
        for (int row = 0; rows != nullptr && row < 7; ++row) {
            for (int column = 0; column < 5; ++column) {
                if ((rows[row] & (0x10 >> column)) != 0) {
                    FillRect(p, left + column * scale, y + row * scale, left + (column + 1) * scale, y + (row + 1) * scale, colour);
                }
            }
        }
    }
}

inline int LineHeight(int scale)
{
    return 11 * scale;
}

inline Picture Render(const std::vector<Line>& lines, int scale)
{
    const int pad = 6 * scale;
    const int line_height = LineHeight(scale);
    const int gap = 5 * scale;
    size_t left_chars = 0;
    size_t right_chars = 0;
    int height = 2 * pad;
    for (const Line& line : lines) {
        // A line without a right part (the title, the hints) may run into the value column.
        if (!line.right.empty()) {
            left_chars = line.left.size() > left_chars ? line.left.size() : left_chars;
        }
        right_chars = line.right.size() > right_chars ? line.right.size() : right_chars;
        height += line_height + (line.gap_before ? gap : 0);
    }
    const int marker = 2 * 6 * scale;   // "> " in front of the selected line
    const int right_x = pad + marker + static_cast<int>(left_chars + 2) * 6 * scale;
    int width = right_x + static_cast<int>(right_chars) * 6 * scale + pad;
    for (const Line& line : lines) {
        if (line.right.empty()) {
            const int w = pad + marker + TextWidth(line.left, scale) + pad;
            width = w > width ? w : width;
        }
    }
    Picture p;
    p.width = width;
    p.height = height;
    p.pixels.assign(static_cast<size_t>(width) * height, kBackground);
    FillRect(&p, 0, 0, width, scale, kBorder);
    FillRect(&p, 0, height - scale, width, height, kBorder);
    FillRect(&p, 0, 0, scale, height, kBorder);
    FillRect(&p, width - scale, 0, width, height, kBorder);
    int y = pad;
    for (const Line& line : lines) {
        y += line.gap_before ? gap : 0;
        if (line.selected) {
            FillRect(&p, scale, y - 2 * scale, width - scale, y + 9 * scale, kSelectedBar);
            DrawText(&p, ">", pad, y, scale, kYellow);
        }
        DrawText(&p, line.left, pad + marker, y, scale, line.left_colour);
        DrawText(&p, line.right, right_x, y, scale, line.right_colour);
        y += line_height;
    }
    return p;
}

}  // namespace menu
