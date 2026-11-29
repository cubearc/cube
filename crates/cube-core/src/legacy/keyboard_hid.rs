//! USB-IF HID Usage Tables 1.7, embedded JSON attachment, usage page 0x07.
pub(super) const USAGES: [Option<&str>; 232] = [
    None,                                           // 0x00
    Some("ErrorRollOver"),                          // 0x01
    Some("POSTFail"),                               // 0x02
    Some("ErrorUndefined"),                         // 0x03
    Some("Keyboard A"),                             // 0x04
    Some("Keyboard B"),                             // 0x05
    Some("Keyboard C"),                             // 0x06
    Some("Keyboard D"),                             // 0x07
    Some("Keyboard E"),                             // 0x08
    Some("Keyboard F"),                             // 0x09
    Some("Keyboard G"),                             // 0x0a
    Some("Keyboard H"),                             // 0x0b
    Some("Keyboard I"),                             // 0x0c
    Some("Keyboard J"),                             // 0x0d
    Some("Keyboard K"),                             // 0x0e
    Some("Keyboard L"),                             // 0x0f
    Some("Keyboard M"),                             // 0x10
    Some("Keyboard N"),                             // 0x11
    Some("Keyboard O"),                             // 0x12
    Some("Keyboard P"),                             // 0x13
    Some("Keyboard Q"),                             // 0x14
    Some("Keyboard R"),                             // 0x15
    Some("Keyboard S"),                             // 0x16
    Some("Keyboard T"),                             // 0x17
    Some("Keyboard U"),                             // 0x18
    Some("Keyboard V"),                             // 0x19
    Some("Keyboard W"),                             // 0x1a
    Some("Keyboard X"),                             // 0x1b
    Some("Keyboard Y"),                             // 0x1c
    Some("Keyboard Z"),                             // 0x1d
    Some("Keyboard 1 and Bang"),                    // 0x1e
    Some("Keyboard 2 and At"),                      // 0x1f
    Some("Keyboard 3 and Hash"),                    // 0x20
    Some("Keyboard 4 and Dollar"),                  // 0x21
    Some("Keyboard 5 and Percent"),                 // 0x22
    Some("Keyboard 6 and Caret"),                   // 0x23
    Some("Keyboard 7 and Ampersand"),               // 0x24
    Some("Keyboard 8 and Star"),                    // 0x25
    Some("Keyboard 9 and Left Bracket"),            // 0x26
    Some("Keyboard 0 and Right Bracket"),           // 0x27
    Some("Keyboard Return Enter"),                  // 0x28
    Some("Keyboard Escape"),                        // 0x29
    Some("Keyboard Delete"),                        // 0x2a
    Some("Keyboard Tab"),                           // 0x2b
    Some("Keyboard Spacebar"),                      // 0x2c
    Some("Keyboard Dash and Underscore"),           // 0x2d
    Some("Keyboard Equals and Plus"),               // 0x2e
    Some("Keyboard Left Brace"),                    // 0x2f
    Some("Keyboard Right Brace"),                   // 0x30
    Some("Keyboard Backslash and Pipe"),            // 0x31
    Some("Keyboard Non-US Hash and Tilde"),         // 0x32
    Some("Keyboard SemiColon and Colon"),           // 0x33
    Some("Keyboard Left Apos and Double"),          // 0x34
    Some("Keyboard Grave Accent and Tilde"),        // 0x35
    Some("Keyboard Comma and LessThan"),            // 0x36
    Some("Keyboard Period and GreaterThan"),        // 0x37
    Some("Keyboard ForwardSlash and QuestionMark"), // 0x38
    Some("Keyboard Caps Lock"),                     // 0x39
    Some("Keyboard F1"),                            // 0x3a
    Some("Keyboard F2"),                            // 0x3b
    Some("Keyboard F3"),                            // 0x3c
    Some("Keyboard F4"),                            // 0x3d
    Some("Keyboard F5"),                            // 0x3e
    Some("Keyboard F6"),                            // 0x3f
    Some("Keyboard F7"),                            // 0x40
    Some("Keyboard F8"),                            // 0x41
    Some("Keyboard F9"),                            // 0x42
    Some("Keyboard F10"),                           // 0x43
    Some("Keyboard F11"),                           // 0x44
    Some("Keyboard F12"),                           // 0x45
    Some("Keyboard PrintScreen"),                   // 0x46
    Some("Keyboard Scroll Lock"),                   // 0x47
    Some("Keyboard Pause"),                         // 0x48
    Some("Keyboard Insert"),                        // 0x49
    Some("Keyboard Home"),                          // 0x4a
    Some("Keyboard PageUp"),                        // 0x4b
    Some("Keyboard Delete Forward"),                // 0x4c
    Some("Keyboard End"),                           // 0x4d
    Some("Keyboard PageDown"),                      // 0x4e
    Some("Keyboard RightArrow"),                    // 0x4f
    Some("Keyboard LeftArrow"),                     // 0x50
    Some("Keyboard DownArrow"),                     // 0x51
    Some("Keyboard UpArrow"),                       // 0x52
    Some("Keypad Num Lock and Clear"),              // 0x53
    Some("Keypad ForwardSlash"),                    // 0x54
    Some("Keypad Star"),                            // 0x55
    Some("Keypad Dash"),                            // 0x56
    Some("Keypad Plus"),                            // 0x57
    Some("Keypad ENTER"),                           // 0x58
    Some("Keypad 1 and End"),                       // 0x59
    Some("Keypad 2 and Down Arrow"),                // 0x5a
    Some("Keypad 3 and PageDn"),                    // 0x5b
    Some("Keypad 4 and Left Arrow"),                // 0x5c
    Some("Keypad 5"),                               // 0x5d
    Some("Keypad 6 and Right Arrow"),               // 0x5e
    Some("Keypad 7 and Home"),                      // 0x5f
    Some("Keypad 8 and Up Arrow"),                  // 0x60
    Some("Keypad 9 and PageUp"),                    // 0x61
    Some("Keypad 0 and Insert"),                    // 0x62
    Some("Keypad Period and Delete"),               // 0x63
    Some("Keyboard Non-US Backslash and Pipe"),     // 0x64
    Some("Keyboard Application"),                   // 0x65
    Some("Keyboard Power"),                         // 0x66
    Some("Keypad Equals"),                          // 0x67
    Some("Keyboard F13"),                           // 0x68
    Some("Keyboard F14"),                           // 0x69
    Some("Keyboard F15"),                           // 0x6a
    Some("Keyboard F16"),                           // 0x6b
    Some("Keyboard F17"),                           // 0x6c
    Some("Keyboard F18"),                           // 0x6d
    Some("Keyboard F19"),                           // 0x6e
    Some("Keyboard F20"),                           // 0x6f
    Some("Keyboard F21"),                           // 0x70
    Some("Keyboard F22"),                           // 0x71
    Some("Keyboard F23"),                           // 0x72
    Some("Keyboard F24"),                           // 0x73
    Some("Keyboard Execute"),                       // 0x74
    Some("Keyboard Help"),                          // 0x75
    Some("Keyboard Menu"),                          // 0x76
    Some("Keyboard Select"),                        // 0x77
    Some("Keyboard Stop"),                          // 0x78
    Some("Keyboard Again"),                         // 0x79
    Some("Keyboard Undo"),                          // 0x7a
    Some("Keyboard Cut"),                           // 0x7b
    Some("Keyboard Copy"),                          // 0x7c
    Some("Keyboard Paste"),                         // 0x7d
    Some("Keyboard Find"),                          // 0x7e
    Some("Keyboard Mute"),                          // 0x7f
    Some("Keyboard Volume Up"),                     // 0x80
    Some("Keyboard Volume Down"),                   // 0x81
    Some("Keyboard Locking Caps Lock"),             // 0x82
    Some("Keyboard Locking Num Lock"),              // 0x83
    Some("Keyboard Locking Scroll Lock"),           // 0x84
    Some("Keypad Comma"),                           // 0x85
    Some("Keypad Equal Sign"),                      // 0x86
    Some("Keyboard International1"),                // 0x87
    Some("Keyboard International2"),                // 0x88
    Some("Keyboard International3"),                // 0x89
    Some("Keyboard International4"),                // 0x8a
    Some("Keyboard International5"),                // 0x8b
    Some("Keyboard International6"),                // 0x8c
    Some("Keyboard International7"),                // 0x8d
    Some("Keyboard International8"),                // 0x8e
    Some("Keyboard International9"),                // 0x8f
    Some("Keyboard LANG1"),                         // 0x90
    Some("Keyboard LANG2"),                         // 0x91
    Some("Keyboard LANG3"),                         // 0x92
    Some("Keyboard LANG4"),                         // 0x93
    Some("Keyboard LANG5"),                         // 0x94
    Some("Keyboard LANG6"),                         // 0x95
    Some("Keyboard LANG7"),                         // 0x96
    Some("Keyboard LANG8"),                         // 0x97
    Some("Keyboard LANG9"),                         // 0x98
    Some("Keyboard Alternate Erase"),               // 0x99
    Some("Keyboard SysReq Attention"),              // 0x9a
    Some("Keyboard Cancel"),                        // 0x9b
    Some("Keyboard Clear"),                         // 0x9c
    Some("Keyboard Prior"),                         // 0x9d
    Some("Keyboard Return"),                        // 0x9e
    Some("Keyboard Separator"),                     // 0x9f
    Some("Keyboard Out"),                           // 0xa0
    Some("Keyboard Oper"),                          // 0xa1
    Some("Keyboard Clear Again"),                   // 0xa2
    Some("Keyboard CrSel Props"),                   // 0xa3
    Some("Keyboard ExSel"),                         // 0xa4
    None,                                           // 0xa5
    None,                                           // 0xa6
    None,                                           // 0xa7
    None,                                           // 0xa8
    None,                                           // 0xa9
    None,                                           // 0xaa
    None,                                           // 0xab
    None,                                           // 0xac
    None,                                           // 0xad
    None,                                           // 0xae
    None,                                           // 0xaf
    Some("Keypad Double 0"),                        // 0xb0
    Some("Keypad Triple 0"),                        // 0xb1
    Some("Thousands Separator"),                    // 0xb2
    Some("Decimal Separator"),                      // 0xb3
    Some("Currency Unit"),                          // 0xb4
    Some("Currency Sub-unit"),                      // 0xb5
    Some("Keypad Left Bracket"),                    // 0xb6
    Some("Keypad Right Bracket"),                   // 0xb7
    Some("Keypad Left Brace"),                      // 0xb8
    Some("Keypad Right Brace"),                     // 0xb9
    Some("Keypad Tab"),                             // 0xba
    Some("Keypad Backspace"),                       // 0xbb
    Some("Keypad A"),                               // 0xbc
    Some("Keypad B"),                               // 0xbd
    Some("Keypad C"),                               // 0xbe
    Some("Keypad D"),                               // 0xbf
    Some("Keypad E"),                               // 0xc0
    Some("Keypad F"),                               // 0xc1
    Some("Keypad XOR"),                             // 0xc2
    Some("Keypad Caret"),                           // 0xc3
    Some("Keypad Percentage"),                      // 0xc4
    Some("Keypad Less"),                            // 0xc5
    Some("Keypad Greater"),                         // 0xc6
    Some("Keypad Ampersand"),                       // 0xc7
    Some("Keypad Double Ampersand"),                // 0xc8
    Some("Keypad Bar"),                             // 0xc9
    Some("Keypad Double Bar"),                      // 0xca
    Some("Keypad Colon"),                           // 0xcb
    Some("Keypad Hash"),                            // 0xcc
    Some("Keypad Space"),                           // 0xcd
    Some("Keypad At"),                              // 0xce
    Some("Keypad Bang"),                            // 0xcf
    Some("Keypad Memory Store"),                    // 0xd0
    Some("Keypad Memory Recall"),                   // 0xd1
    Some("Keypad Memory Clear"),                    // 0xd2
    Some("Keypad Memory Add"),                      // 0xd3
    Some("Keypad Memory Subtract"),                 // 0xd4
    Some("Keypad Memory Multiply"),                 // 0xd5
    Some("Keypad Memory Divide"),                   // 0xd6
    Some("Keypad Plus Minus"),                      // 0xd7
    Some("Keypad Clear"),                           // 0xd8
    Some("Keypad Clear Entry"),                     // 0xd9
    Some("Keypad Binary"),                          // 0xda
    Some("Keypad Octal"),                           // 0xdb
    Some("Keypad Decimal"),                         // 0xdc
    Some("Keypad Hexadecimal"),                     // 0xdd
    None,                                           // 0xde
    None,                                           // 0xdf
    Some("Keyboard LeftControl"),                   // 0xe0
    Some("Keyboard LeftShift"),                     // 0xe1
    Some("Keyboard LeftAlt"),                       // 0xe2
    Some("Keyboard Left GUI"),                      // 0xe3
    Some("Keyboard RightControl"),                  // 0xe4
    Some("Keyboard RightShift"),                    // 0xe5
    Some("Keyboard RightAlt"),                      // 0xe6
    Some("Keyboard Right GUI"),                     // 0xe7
];
