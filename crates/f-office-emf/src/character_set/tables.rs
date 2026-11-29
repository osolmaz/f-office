//! The single-byte code pages of WMF text: the characters of the bytes 0x80 to 0xFF of
//! each, with U+FFFD for a byte that the page does not define. A generator wrote them
//! from the code page tables that Microsoft published through the Unicode Consortium, as
//! Python's codecs carry them; do not edit by hand.

/// The single-byte code pages, in the order of [`UPPER_HALVES`].
pub(super) const CODE_PAGES: [u16; 11] = [
    437, 874, 1250, 1251, 1252, 1253, 1254, 1255, 1256, 1257, 1258,
];

/// For each code page of [`CODE_PAGES`], the 128 characters of the bytes 0x80 to 0xFF.
pub(super) const UPPER_HALVES: [&str; 11] = [
    // Code page 437, from `VENDORS/MICSFT/PC/CP437.TXT`.
    "\
    Çüéâäàåç\
    êëèïîìÄÅ\
    ÉæÆôöòûù\
    ÿÖÜ¢£¥₧ƒ\
    áíóúñÑªº\
    ¿⌐¬½¼¡«»\
    ░▒▓│┤╡╢╖\
    ╕╣║╗╝╜╛┐\
    └┴┬├─┼╞╟\
    ╚╔╩╦╠═╬╧\
    ╨╤╥╙╘╒╓╫\
    ╪┘┌█▄▌▐▀\
    αßΓπΣσµτ\
    ΦΘΩδ∞φε∩\
    ≡±≥≤⌠⌡÷≈\
    °∙·√ⁿ²■\u{00A0}",
    // Code page 874, from `MAPPINGS/VENDORS/MICSFT/WINDOWS/CP874.TXT`.
    "\
    €����…��\
    ��������\
    �‘’“”•–—\
    ��������\
    \u{00A0}กขฃคฅฆง\
    จฉชซฌญฎฏ\
    ฐฑฒณดตถท\
    ธนบปผฝพฟ\
    ภมยรฤลฦว\
    ศษสหฬอฮฯ\
    ะ\u{0E31}าำ\u{0E34}\u{0E35}\u{0E36}\u{0E37}\
    \u{0E38}\u{0E39}\u{0E3A}����฿\
    เแโใไๅๆ\u{0E47}\
    \u{0E48}\u{0E49}\u{0E4A}\u{0E4B}\u{0E4C}\u{0E4D}\u{0E4E}๏\
    ๐๑๒๓๔๕๖๗\
    ๘๙๚๛����",
    // Code page 1250, from `MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1250.TXT`.
    "\
    €�‚�„…†‡\
    �‰Š‹ŚŤŽŹ\
    �‘’“”•–—\
    �™š›śťžź\
    \u{00A0}ˇ˘Ł¤Ą¦§\
    ¨©Ş«¬\u{00AD}®Ż\
    °±˛ł´µ¶·\
    ¸ąş»Ľ˝ľż\
    ŔÁÂĂÄĹĆÇ\
    ČÉĘËĚÍÎĎ\
    ĐŃŇÓÔŐÖ×\
    ŘŮÚŰÜÝŢß\
    ŕáâăäĺćç\
    čéęëěíîď\
    đńňóôőö÷\
    řůúűüýţ˙",
    // Code page 1251, from `MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1251.TXT`.
    "\
    ЂЃ‚ѓ„…†‡\
    €‰Љ‹ЊЌЋЏ\
    ђ‘’“”•–—\
    �™љ›њќћџ\
    \u{00A0}ЎўЈ¤Ґ¦§\
    Ё©Є«¬\u{00AD}®Ї\
    °±Ііґµ¶·\
    ё№є»јЅѕї\
    АБВГДЕЖЗ\
    ИЙКЛМНОП\
    РСТУФХЦЧ\
    ШЩЪЫЬЭЮЯ\
    абвгдежз\
    ийклмноп\
    рстуфхцч\
    шщъыьэюя",
    // Code page 1252, from `MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1252.TXT`.
    "\
    €�‚ƒ„…†‡\
    ˆ‰Š‹Œ�Ž�\
    �‘’“”•–—\
    ˜™š›œ�žŸ\
    \u{00A0}¡¢£¤¥¦§\
    ¨©ª«¬\u{00AD}®¯\
    °±²³´µ¶·\
    ¸¹º»¼½¾¿\
    ÀÁÂÃÄÅÆÇ\
    ÈÉÊËÌÍÎÏ\
    ÐÑÒÓÔÕÖ×\
    ØÙÚÛÜÝÞß\
    àáâãäåæç\
    èéêëìíîï\
    ðñòóôõö÷\
    øùúûüýþÿ",
    // Code page 1253, from `MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1253.TXT`.
    "\
    €�‚ƒ„…†‡\
    �‰�‹����\
    �‘’“”•–—\
    �™�›����\
    \u{00A0}΅Ά£¤¥¦§\
    ¨©�«¬\u{00AD}®―\
    °±²³΄µ¶·\
    ΈΉΊ»Ό½ΎΏ\
    ΐΑΒΓΔΕΖΗ\
    ΘΙΚΛΜΝΞΟ\
    ΠΡ�ΣΤΥΦΧ\
    ΨΩΪΫάέήί\
    ΰαβγδεζη\
    θικλμνξο\
    πρςστυφχ\
    ψωϊϋόύώ�",
    // Code page 1254, from `MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1254.TXT`.
    "\
    €�‚ƒ„…†‡\
    ˆ‰Š‹Œ���\
    �‘’“”•–—\
    ˜™š›œ��Ÿ\
    \u{00A0}¡¢£¤¥¦§\
    ¨©ª«¬\u{00AD}®¯\
    °±²³´µ¶·\
    ¸¹º»¼½¾¿\
    ÀÁÂÃÄÅÆÇ\
    ÈÉÊËÌÍÎÏ\
    ĞÑÒÓÔÕÖ×\
    ØÙÚÛÜİŞß\
    àáâãäåæç\
    èéêëìíîï\
    ğñòóôõö÷\
    øùúûüışÿ",
    // Code page 1255, from `MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1255.TXT`.
    "\
    €�‚ƒ„…†‡\
    ˆ‰�‹����\
    �‘’“”•–—\
    ˜™�›����\
    \u{00A0}¡¢£₪¥¦§\
    ¨©×«¬\u{00AD}®¯\
    °±²³´µ¶·\
    ¸¹÷»¼½¾¿\
    \u{05B0}\u{05B1}\u{05B2}\u{05B3}\u{05B4}\u{05B5}\u{05B6}\u{05B7}\
    \u{05B8}\u{05B9}�\u{05BB}\u{05BC}\u{05BD}־\u{05BF}\
    ׀\u{05C1}\u{05C2}׃װױײ׳\
    ״�������\
    אבגדהוזח\
    טיךכלםמן\
    נסעףפץצק\
    רשת��\u{200E}\u{200F}�",
    // Code page 1256, from `MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1256.TXT`.
    "\
    €پ‚ƒ„…†‡\
    ˆ‰ٹ‹Œچژڈ\
    گ‘’“”•–—\
    ک™ڑ›œ\u{200C}\u{200D}ں\
    \u{00A0}،¢£¤¥¦§\
    ¨©ھ«¬\u{00AD}®¯\
    °±²³´µ¶·\
    ¸¹؛»¼½¾؟\
    ہءآأؤإئا\
    بةتثجحخد\
    ذرزسشصض×\
    طظعغـفقك\
    àلâمنهوç\
    èéêëىيîï\
    \u{064B}\u{064C}\u{064D}\u{064E}ô\u{064F}\u{0650}÷\
    \u{0651}ù\u{0652}ûü\u{200E}\u{200F}ے",
    // Code page 1257, from `MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1257.TXT`.
    "\
    €�‚�„…†‡\
    �‰�‹�¨ˇ¸\
    �‘’“”•–—\
    �™�›�¯˛�\
    \u{00A0}�¢£¤�¦§\
    Ø©Ŗ«¬\u{00AD}®Æ\
    °±²³´µ¶·\
    ø¹ŗ»¼½¾æ\
    ĄĮĀĆÄÅĘĒ\
    ČÉŹĖĢĶĪĻ\
    ŠŃŅÓŌÕÖ×\
    ŲŁŚŪÜŻŽß\
    ąįāćäåęē\
    čéźėģķīļ\
    šńņóōõö÷\
    ųłśūüżž˙",
    // Code page 1258, from `MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1258.TXT`.
    "\
    €�‚ƒ„…†‡\
    ˆ‰�‹Œ���\
    �‘’“”•–—\
    ˜™�›œ��Ÿ\
    \u{00A0}¡¢£¤¥¦§\
    ¨©ª«¬\u{00AD}®¯\
    °±²³´µ¶·\
    ¸¹º»¼½¾¿\
    ÀÁÂĂÄÅÆÇ\
    ÈÉÊË\u{0300}ÍÎÏ\
    ĐÑ\u{0309}ÓÔƠÖ×\
    ØÙÚÛÜƯ\u{0303}ß\
    àáâăäåæç\
    èéêë\u{0301}íîï\
    đñ\u{0323}óôơö÷\
    øùúûüư₫ÿ",
];
