//! The symbol maps: for each symbol font, the Unicode character of each code 0x20 to
//! 0xFF, with U+FFFD for a code that holds no symbol. A generator wrote them from the
//! table of the npm package `dingbat-to-unicode` 1.0.2, with three changes for Symbol: no
//! symbol at 0xF0, and the mathematical angle brackets U+27E8 and U+27E9 at 0xE1 and
//! 0xF1; do not edit by hand.
//!
//! The package's table is under this notice:
//!
//! Copyright (c) 2021, Michael Williamson
//! All rights reserved.
//!
//! Redistribution and use in source and binary forms, with or without
//! modification, are permitted provided that the following conditions are met:
//!
//! 1. Redistributions of source code must retain the above copyright notice, this
//!    list of conditions and the following disclaimer.
//! 2. Redistributions in binary form must reproduce the above copyright notice,
//!    this list of conditions and the following disclaimer in the documentation
//!    and/or other materials provided with the distribution.
//!
//! THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
//! ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
//! WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
//! DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE LIABLE FOR
//! ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
//! (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
//! LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND
//! ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
//! (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
//! SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

/// For each symbol font, in the order of [`super::SymbolFont::ALL`], the 224 characters
/// of the codes 0x20 to 0xFF.
pub(super) const CODES: [&str; 5] = [
    // Symbol.
    "\
    \u{20}!∀#∃%&∍\
    ()*+,−./\
    01234567\
    89:;<=>?\
    ≅ΑΒΧΔΕΦΓ\
    ΗΙϑΚΛΜΝΟ\
    ΠΘΡΣΤΥςΩ\
    ΞΨΖ[∴]⊥_\
    ‾αβχδεφγ\
    ηιϕκλμνο\
    πθρστυϖω\
    ξψζ{|}~\u{FFFD}\
    \u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\
    \u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\
    \u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\
    \u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\
    €ϒ′≤⁄∞ƒ♣\
    ♦♥♠↔←↑→↓\
    °±″≥×∝∂•\
    ÷≠≡≈…⏐⎯↵\
    ℵℑℜ℘⊗⊕∅∩\
    ∪⊃⊇⊄⊂⊆∈∉\
    ∠∇®©™∏√⋅\
    ¬∧∨⇔⇐⇑⇒⇓\
    ◊⟨®©™∑⎛⎜\
    ⎝⎡⎢⎣⎧⎨⎩⎪\
    \u{FFFD}⟩∫⌠⎮⌡⎞⎟\
    ⎠⎤⎥⎦⎫⎬⎭\u{FFFD}\
    ",
    // Wingdings.
    "\
    \u{20}🖉✂✁👓🕭🕮🕯\
    🕿✆🖂🖃📪📫📬📭\
    🗀🗁🗎🗏🗐🗄⌛🖮\
    🖰🖲🖳🖴🖫🖬✇✍\
    🖎✌🖏👍👎☜☞☝\
    ☟🖐☺😐☹💣🕱🏳\
    🏱✈☼🌢❄🕆✞🕈\
    ✠✡☪☯🕉☸♈♉\
    ♊♋♌♍♎♏♐♑\
    ♒♓🙰🙵⚫🔾◼🞏\
    🞐❑❒🞟⧫◆❖⬩\
    ⌧⮹⌘🏵🏶🙶🙷▯\
    🄋➀➁➂➃➄➅➆\
    ➇➈➉🄌➊➋➌➍\
    ➎➏➐➑➒➓🙢🙠\
    🙡🙣🙞🙜🙝🙟∙•\
    ⬝⭘🞆🞈🞊🞋🔿▪\
    🞎🟁🟅★🟋🟏🟓🟑\
    ⯐⌖⯎⯏⯑✪✰🕐\
    🕑🕒🕓🕔🕕🕖🕗🕘\
    🕙🕚🕛⮰⮱⮲⮳⮴\
    ⮵⮶⮷🙪🙫🙕🙔🙗\
    🙖🙐🙑🙒🙓⌫⌦⮘\
    ⮚⮙⮛⮈⮊⮉⮋🡨\
    🡪🡩🡫🡬🡭🡯🡮🡸\
    🡺🡹🡻🡼🡽🡿🡾⇦\
    ⇨⇧⇩⬄⇳⬁⬀⬃\
    ⬂🢬🢭🗶✓🗷🗹\u{FFFD}\
    ",
    // Wingdings 2.
    "\
    \u{20}🖊🖋🖌🖍✄✀🕾\
    🕽🗅🗆🗇🗈🗉🗊🗋\
    🗌🗍📋🗑🗔🖵🖶🖷\
    🖸🖭🖯🖱🖒🖓🖘🖙\
    🖚🖛👈👉🖜🖝🖞🖟\
    🖠🖡👆👇🖢🖣🖑🗴\
    🗸🗵☑⮽☒⮾⮿🛇\
    ⦸🙱🙴🙲🙳‽🙹🙺\
    🙻🙦🙤🙥🙧🙚🙘🙙\
    🙛⓪①②③④⑤⑥\
    ⑦⑧⑨⑩⓿❶❷❸\
    ❹❺❻❼❽❾❿\u{FFFD}\
    ☉🌕☽☾⸿✝🕇🕜\
    🕝🕞🕟🕠🕡🕢🕣🕤\
    🕥🕦🕧🙨🙩⋅🞄⦁\
    ●○🞅🞇🞉⊙⦿🞌\
    🞍◾■□🞑🞒🞓🞔\
    ▣🞕🞖🞗🞘⬩⬥◇\
    🞚◈🞛🞜🞝🞞⬪⬧\
    ◊🞠◖◗⯊⯋⯀⯁\
    ⬟⯂⬣⬢⯃⯄🞡🞢\
    🞣🞤🞥🞦🞧🞨🞩🞪\
    🞫🞬🞭🞮🞯🞰🞱🞲\
    🞳🞴🞵🞶🞷🞸🞹🞺\
    🞻🞼🞽🞾🞿🟀🟂🟄\
    🟆🟉🟊✶🟌🟎🟐🟒\
    ✹🟃🟇✯🟍🟔⯌⯍\
    ※⁂\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\
    ",
    // Wingdings 3.
    "\
    \u{20}⭠⭢⭡⭣⭦⭧⭩\
    ⭨⭰⭲⭱⭳⭶⭸⭻\
    ⭽⭤⭥⭪⭬⭫⭭⭍\
    ⮠⮡⮢⮣⮤⮥⮦⮧\
    ⮐⮑⮒⮓⮀⮃⭾⭿\
    ⮄⮆⮅⮇⮏⮍⮎⮌\
    ⭮⭯⎋⌤⌃⌥␣⍽\
    ⇪⮸🢠🢡🢢🢣🢤🢥\
    🢦🢧🢨🢩🢪🢫🡐🡒\
    🡑🡓🡔🡕🡗🡖🡘🡙\
    ▲▼△▽◀▶◁▷\
    ◣◢◤◥🞀🞂🞁\u{FFFD}\
    🞃⯅⯆⯇⯈⮜⮞⮝\
    ⮟🠐🠒🠑🠓🠔🠖🠕\
    🠗🠘🠚🠙🠛🠜🠞🠝\
    🠟🠀🠂🠁🠃🠄🠆🠅\
    🠇🠈🠊🠉🠋🠠🠢🠤\
    🠦🠨🠪🠬🢜🢝🢞🢟\
    🠮🠰🠲🠴🠶🠸🠺🠹\
    🠻🢘🢚🢙🢛🠼🠾🠽\
    🠿🡀🡂🡁🡃🡄🡆🡅\
    🡇⮨⮩⮪⮫⮬⮭⮮\
    ⮯🡠🡢🡡🡣🡤🡥🡧\
    🡦🡰🡲🡱🡳🡴🡵🡷\
    🡶🢀🢂🢁🢃🢄🢅🢇\
    🢆🢐🢒🢑🢓🢔🢖🢕\
    🢗\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\
    \u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}\
    ",
    // Webdings.
    "\
    \u{20}🕷🕸🕲🕶🏆🎖🖇\
    🗨🗩🗰🗱🌶🎗🙾🙼\
    🗕🗖🗗⏴⏵⏶⏷⏪\
    ⏩⏮⏭⏸⏹⏺🗚🗳\
    🛠🏗🏘🏙🏚🏜🏭🏛\
    🏠🏖🏝🛣🔍🏔👁👂\
    🏞🏕🛤🏟🛳🕬🕫🕨\
    🔈🎔🎕🗬🙽🗭🗪🗫\
    ⮔✔🚲⬜🛡📦🛱⬛\
    🚑🛈🛩🛰🟈🕴⬤🛥\
    🚔🗘🗙❓🛲🚇🚍⛳\
    ⦸⊖🚭🗮⏐🗯🗲\u{FFFD}\
    🚹🚺🛉🛊🚼👽🏋⛷\
    🏂🏌🏊🏄🏍🏎🚘🗠\
    🛢💰🏷💳👪🗡🗢🗣\
    ✯🖄🖅🖃🖆🖹🖺🖻\
    🕵🕰🖽🖾📋🗒🗓🕮\
    📚🗞🗟🗃🗂🖼🎭🎜\
    🎘🎙🎧💿🎞📷🎟🎬\
    📽📹📾📻🎚🎛📺💻\
    🖥🖦🖧🕹🎮🕻🕼📟\
    🖁🖀🖨🖩🖿🖪🗜🔒\
    🔓🗝📥📤🕳🌣🌤🌥\
    🌦☁🌨🌧🌩🌪🌬🌫\
    🌜🌡🛋🛏🍽🍸🛎🛍\
    Ⓟ♿🛆🖈🎓🗤🗥🗦\
    🗧🛪🐿🐦🐟🐕🐈🙬\
    🙮🙭🙯🗺🌍🌏🌎🕊\
    ",
];
