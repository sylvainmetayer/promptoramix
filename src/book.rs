//! Généré par `cargo run --release --example make_book`, ne pas éditer.
//! Empreinte Zobrist de la position -> coup, en notation canonique.

pub const BOOK: &[(u64, &str)] = &[
    (0x0c8a10d4b7cc4389, "4Lsr15"), // « 4Lr38 », prof. 13
    (0x86ca4260f4d8706a, "3Ir16"),  // « 4Lsr15 », prof. 13
    (0x8c4fd46a7044deea, "3Ir12"),  // « 4Lsr15 4Lsr11 2r16 », prof. 14
    (0x692384aa2deaff28, "3Ir17"),  // « 4Lr36 3Ir16 », prof. 13
    (0xfe9586d0fcde11ab, "3Ir15"),  // « 4Lr35 » = 3Ir15, prof. 0
    (0x2382c6d7297a47ff, "2r16"),   // « 4Lr35 3Ir15 2r16 », prof. 12
    (0xb1af7b91411b06bb, "3Ir16"),  // « 4Lr36 », prof. 13
    (0x842dee59bb0bd2e4, "4Lsr11"), // « 4Lr36 3Ir16 3Ir16 » sauf 4Lr38, score -220, prof. 13
    (0x51cea60ad7c34790, "4Lr37"),  // « 4Tr23 », prof. 13
    (0xde83a63cf7304120, "4Lsr14"), // « 3Lr23 4Lr14 », prof. 14
    (0x7b54ef8bbbc8fd9f, "4Lr38"),  // « 4Tr21 », score -1388, prof. 13
    (0x1e41838f9e27ca1a, "3Ir15"),  // « 4Tr21 4Lr35 4Lr38 », prof. 14
    (0x05aee2843c211fe7, "4Lsr15"), // « 3Lr28 », prof. 11
    (0x83624b21f2ac69f1, "4Lsr11"), // « 3Lr28 4Lr35 4Lr15 », prof. 12
    (0x3219d594b69d1a58, "4Tr27"),  // « 4Tr22 », prof. 12
    (0xdc0b78bca6192afd, "4S1"),    // « 4Tr22 4Lr38 4Lsr15 », prof. 12
    (0x90477b044681e87d, "4Lr25"),  // « 3Ir14 3Ir14 », prof. 12
    (0x139fe28d59ffd6d4, "4Lr32"),  // « 4Lr38 4Lsr14 4Lsr34 », prof. 14
    (0x1543b001eb48b4a7, "4Ss5"),   // « 4Tr23 4Lr37 4Lr17 » = 4Ss5, prof. 0
    (0xb67f6f4f9cda1fbe, "4S4"),    // « 4Tr23 4Lr37 4Tr14 », prof. 13
    (0xeb836a65d7abe33d, "3Ir12"),  // « 4Lr38 4Lsr14 4Lsr11 », prof. 14
    (0x6dddffa005356173, "3Ir16"),  // « 4Lsr15 4Lsr11 2r12 », prof. 13
    (0x0f8f9743e86dcdf7, "4Lsr13"), // « 4Lr35 3Ir15 4Sr16 », prof. 13
    (0x8ad537821acaf5b2, "4Lsr14"), // « 4Lr36 3Ir16 4Sr17 », prof. 13
    (0x4a0f31f72788b59b, "4Lsr15"), // « 4Lr38 4Lsr13 2r18 », prof. 13
    (0x420cc75c50621376, "4Lr37"),  // « 4Lsr15 3Ir16 4Ssr13 », prof. 13
    (0x01f47f1889411f52, "4Lr31"),  // « 4Lr35 2r15 4Tr27 », prof. 14
    (0xdb2062f97fb83bfb, "3Ir18"),  // « 4Tr21 4Lsr17 4Lsr14 », prof. 13
    (0x55326caa85dbd08e, "3Ir14"),  // « 3Lr28 4Lsr13 4Lr36 », prof. 14
    (0x69dfa9770bcaa2d2, "3Ir18"),  // « 4Tr22 4Lsr17 4Lsr15 », prof. 14
    (0xb2837c9b5bb384a6, "3Ir12"),  // « 3Lr28 4Lr32 4Lr36 », prof. 14
    (0x79836f0953288c05, "3Ir12"),  // « 4Lr38 4Lr32 4Tr25 », prof. 14
    (0xe61481ffcf701bc4, "4Lr38"),  // « 2r15 », prof. 12
    (0xc2de67fa2ecb81a0, "3Ir12"),  // « 2r15 4Lr32 3Ir15 », prof. 13
    (0x4cf25b68f7cd6de3, "4Tr13"),  // « 2r15 4Lr32 3Ir15 3Ir12 3Ir12 », prof. 12
    (0x8ea0adae0e2145c9, "4Lr14"),  // « 3Lr23 », prof. 12
    (0x4d272f84054543a1, "3Ir16"),  // « 3Lr23 4Lr14 4Lsr14 3Ir13 », prof. 15
    (0x35ed8405f5ccd8d0, "3Ir11"),  // « 3Lr23 4Lr14 4Lsr14 3Ir13 4Lr33 3Lr26 », prof. 15
    (0x231f563fa4d9ff65, "3Ir18"),  // « 3Lr23 4Lr38 3Ir14 », prof. 14
    (0x12a000a91a0041f7, "3Lr26"),  // « 3Lr23 4Lr38 3Ir14 3Ir18 2r18 », prof. 14
    (0xf2dd609c9709c7cf, "4Lsr18"), // « 4Lsr15 3Ir16 3Ir15 » = 4Lsr18, prof. 0
    (0xba4521a519f20b28, "4Tr22"),  // « 4Lsr15 3Ir16 3Ir15 4Lsr35 4Tr27 », prof. 7
    (0x76401413df6f0b45, "4Lr14"),  // « 4Lsr15 3Ir16 4Lsr13 », prof. 14
    (0x518d1ac7bc04efe5, "4Lr17"),  // « 4Lsr15 3Ir16 4Lsr13 4Lr37 3Ir16 », prof. 15
    (0x6a26bd910dbd3aa2, "3Ir18"),  // « 4Tr22 4Tr27 3Ir13 », prof. 14
    (0xbd859f59171bb738, "4Lr16"),  // « 4Tr22 4Tr27 3Ir13 2r13 4Lsr15 », prof. 16
    (0x4f2deda537f85c9b, "4Lr34"),  // « 4Tr27 » = 4Lr34, prof. 0
    (0x738b9a53c26d5276, "4S5"),    // « 4Tr25 » sauf 4Lsr12 4Tr21, score -1884, prof. 13
    (0x6a67f6371e918156, "14"), // « 4Lr38 4Lsr15 4Lsr35 4Lr33 2r16 3Ir13 13 2r16 17 », score 999986, prof. 14
    (0xc055f78da60d9907, "3Ir17"), // « 4Lr34 4Lr36 4Lsr35 4Lsr15 », score 2094, prof. 16
    (0xd1c2fe983f5cc909, "3Lr35"), // « 4Lr34 4Lr36 4Lsr35 4Lsr15 3Ir17 3Ir12 2r14 3Lr24 » sauf 4Tr34, score 999987, prof. 14
    (0x7b7785e91274fae6, "2r11"),  // « 4Lr34 4Lr31 » sauf 3Ir14 4Tr26, score 2062, prof. 13
    (0x40646bc05890b990, "12"), // « 4Lr34 4Lr31 3Ir14 2r14 4Sr15 3Ir11 11 14 » sauf 25, score 5335, prof. 15
    (0x30e4d3a53097d4e3, "4Lsr11"), // « 4Tr24 », score -980, prof. 13
    (0x91ef4548c6c2ce6e, "4Tr27"), // « 4Lr34 3Ir14 3Ir15 4Lsr12 4Lr14 3Lr34 », score 4693, prof. 15
    (0x78ce845174ee7a15, "2r19"), // « 4Lr34 3Ir14 3Ir15 4Lsr12 4Lr14 3Lr24 3Lr36 4Sr17 4Tr26 4Ss7 » sauf 4Ss7 4Tr17, score -999987, prof. 13
    (0xba19d48b82bf07f7, "4Lsr17"), // « 4Lr33 3Ir13 3Ir13 » sauf 4Lr35, score -902, prof. 14
    (0xa3f2aa5f3607b08b, "4Lr32"), // « 4Lsr14 4Lr37 17 » sauf 4Lsr11, score -867, prof. 15
    (0x38d3c0a0168c0510, "3Lr32"), // « 4Lsr14 4Lr37 3Ir17 » = 3Lr32, prof. 0
    (0xc32029cf9bf9a5a1, "18"), // « 4Tr24 4Lsr11 4Lsr31 4Lr38 3Ir15 » sauf 2r15 3Ir18, score -6728, prof. 14
    (0x844d348232c93b1c, "4Lr34"), // « 4Tr21 4Lr38 4Lr18 » = 4Lr34, prof. 0
    (0x6ef4b332d26bb3d4, "2r15"), // « 4Tr21 4Lr38 4Lsr14 » = 2r15, prof. 0
    (0x84ebb4a0114cf0aa, "3Lr23"), // « 4Lsr11 4Lsr17 » sauf 4Lsr37, score 935, prof. 13
    (0x3f43d0fd4115ce1f, "3Lr24"), // « 4Lr33 3Ir13 4Lsr15 4Lsr11 3Ir13 4Lsr31 2r16 2r11 2r11 » sauf 16 3Lr38, score -999986, prof. 14
    (0x354923baf4ff461a, "4Lsr12"), // « 4Lsr14 4Lr37 4Lr17 » sauf 4Lsr11, score -1123, prof. 14
    (0xa7fc5700afbac0df, "2r11"), // « 4Tr24 4Lsr11 4Lsr31 4Lr38 4Lr31 » sauf 4Tr16, score -4816, prof. 16
    (0x92d8ddc30c11709b, "2r12"), // « 4Tr24 4Lsr11 4Lsr31 4Lr38 4Lsr11 » sauf 3Ir13 3Ir18, score -4077, prof. 14
    (0x1e43005434d73ccf, "2r13"), // « 4Lr34 3Ir14 3Ir15 4Lr31 3Lr12 2r11 » sauf 4Lr14, score 1319, prof. 15
    (0x49436f810b4dfe0e, "2r11"), // « 4Lr34 3Ir14 3Ir15 4Lsr12 4Lr14 3Lr24 4Tr31 11 » sauf 3Lr36, score 999983, prof. 16
    (0x09b1dce01d0c423b, "3Lr26"), // « 4Lr36 3Ir16 3Ir17 4Lsr12 4Lr16 » sauf 3Lr36, score -153, prof. 16
    (0x98354ffcf0be6f35, "4Lsr11"), // « 4Lsr14 4Lr37 2r17 » sauf 4Lr32, score -1763, prof. 13
    (0x688f0e64434e6d36, "3Ir12"), // « 4Tr24 4Lsr11 2r15 4Lr38 4Lr18 » sauf 2r12, score -999984, prof. 17
    (0x22c7ccbb79a4b94e, "4Tr15"), // « 4Tr24 4Lsr11 3Ir14 3Ir12 2r12 » sauf 4Lr14, score -201, prof. 13
    (0x10608ab04ca3b3f7, "4Lr34"), // « b » = 4Lr34, prof. 0
    (0x7846564b282360f8, "4Lsr18"), // « 4Tr24 4Lsr11 4Lsr31 » sauf 4Lr38, score -2859, prof. 14
    (0x396d1d9b573dd135, "3Ir17"), // « 4Lsr11 4Lr34 2r12 4Lsr16 3Ir14 » sauf 2r17, score 5553, prof. 13
    (0x2e1830aa856ce42d, "2r15"),  // « 4Tr24 4Lsr11 3Ir15 3Ir12 2r12 » = 2r15, prof. 0
    (0x877fffe62a2aa627, "3Lr28"), // « 4Tr24 4Lsr11 2r15 3Ir12 12 2r15 3Ir14 4Lsr34 3Lr34 » sauf 4Ss6, score 999986, prof. 14
    (0x4ce12e94ffdc1668, "3L1"), // « 4Lr34 4Lsr18 3Ir14 2r14 4Ss5 3Ir19 2r19 3Lr21 » sauf 4Lr12, score 5154, prof. 15
    (0x582c0841e113be60, "4S2"), // « 4Tr21 4Lr38 4Lsr14 2r18 4Tr12 » = 4S2, prof. 0
    (0xa6f62e70680f51b2, "3Ir18"), // « 4Tr21 4Lr38 4Lsr14 2r18 4Ss2 » = 3Ir18, prof. 0
    (0x72920ed48aa0c100, "2r11"), // « 4Tr24 4Lsr11 4Lsr31 4Lsr18 4Lr31 » = 2r11, prof. 0
    (0x05a6880763368bbd, "15"),  // « 4Lsr14 4Lr37 17 4Lr32 3Ir15 » = 15, prof. 0
    (0x0092e5f10b357a64, "2r18"), // « 4Lsr11 4Lsr17 3Lr23 2r12 » = 2r18, prof. 0
    (0xa4b8c8f96a2925b8, "3Lr27"), // « 4Lr36 3Ir16 3Ir16 4Lsr11 4Lsr18 » = 3Lr27, prof. 0
    (0xc80f66e9e5f65354, "3Lr23"), // « 4Lr36 3Ir16 3Ir16 4Lsr11 3Lr28 » = 3Lr23, prof. 0
    (0x98f37f06fb5c40de, "4S1"), // « 4Lr33 3Ir13 3Ir13 4Lsr17 3Lr21 » = 4S1, prof. 0
    (0x4cf7bfd404b5a836, "3Ir13"), // « 3Lr23 4Lr14 3Lr34 » = 3Ir13, prof. 0
    (0xc7bbf62b4ba62da1, "3Lr13"), // « 3Lr28 4Lr32 4Lr36 3Ir12 2r12 » = 3Lr13, prof. 0
    (0x654ca246cb03b239, "4S4"), // « 4Lr38 4Lsr14 4Lsr34 4Lr32 3Lr24 » = 4S4, prof. 0
    (0xa73d9aadd4530a80, "4S7"), // « 4Tr24 4Lsr11 4Lsr31 4Lsr18 4Lr31 2r11 3Ir13 » = 4S7, prof. 0
    (0xa9fee6fed77103fb, "4Ssr11"), // « 3Lr23 4Lr38 3Ir14 3Ir18 2r18 3Lr26 4Tr36 » = 4Ssr11, prof. 0
    (0x8ac40a61f3e4df80, "4Lr18"),  // « 4Tr21 4Lr35 4Lr38 3Ir15 3Ir15 » = 4Lr18, prof. 0
    (0x9196987736b70663, "4Ss3"),   // « 4Tr22 4Lsr17 4Lsr15 3Ir18 3Ir18 » = 4Ss3, prof. 0
    (0x236953f942c59f4a, "2r15"),   // « 4Tr21 4Lsr17 4Lsr14 3Ir18 3Ir18 » = 2r15, prof. 0
    (0xb1934399ae2422bb, "4Ss7"),   // « 4Lr36 3Ir16 4Ss7 » = 4Ss7, prof. 0
    (0x942a1256ceece3c2, "18"),     // « 4Lr38 4Lsr14 4Lsr34 4Lr32 3Ir18 » = 18, prof. 0
    (0x9ebbe0d5c7be4a3a, "2r15"),   // « 4Lr38 4Lsr14 4Lsr11 3Ir12 2r12 » = 2r15, prof. 0
    (0x1b5937e95975b2db, "4Sr11"),  // « 4Tr22 4Tr27 4Tr31 » = 4Sr11, prof. 0
    (0xf459c8f658f87650, "3Lr34"),  // « 4Lsr15 3Ir16 4Lsr13 4Lr14 3Ir16 » = 3Lr34, prof. 0
    (0x8126b84ce81853d9, "3Ir13"),  // « 4Lr38 4Lsr15 4Lsr12 » = 3Ir13, prof. 0
    (0xb317062ad098271e, "4Sr13"),  // « 3Lr28 4Lr32 4Lr36 3Ir12 3Ir12 » = 4Sr13, prof. 0
    (0xe5a01958c8f98130, "3Ir15"),  // « 4Lsr14 4Lr37 17 4Lr32 12 » = 3Ir15, prof. 0
    (0xacb1be715773d664, "4Tr12"), // « 4Tr21 4Lsr17 4Lsr14 3Ir18 3Ir18 2r15 4Ss2 » = 4Tr12, prof. 0
    (0x47ef400b876c1a29, "3Ir15"), // « 4Tr21 4Lr38 4Lsr14 2r18 4Tr12 4S2 3Ir18 » = 3Ir15, prof. 0
    (0x334f57574794d95f, "4Tr31"), // « 4Tr22 4Lsr17 4Lsr15 3Ir18 3Ir18 4Ss3 4S1 » = 4Tr31, prof. 0
    (0x7dabcdfa48cd236b, "3Ir15"), // « 4Lsr14 4Lr37 2r17 4Lsr11 2r12 » = 3Ir15, prof. 0
    (0xa9758dff9c2fd472, "3L1"),   // « 4Tr21 4Lsr17 4Lsr14 3Ir18 3Ir18 2r15 4S1 » = 3L1, prof. 0
    (0x5496ef52184ff600, "2r14"), // « 3Lr23 4Lr38 3Ir14 3Ir18 2r18 3Lr26 4Tr36 4Ssr11 3Lr32 » = 2r14, prof. 0
    (0xa1d427465f0032de, "2r13"), // « 4Lr36 3Ir16 3Ir17 4Lsr12 4Lr16 3Lr26 3Lr38 » = 2r13, prof. 0
    (0xbba8988b83d0f7c3, "4Ss3"), // « 4Tr22 4Lsr17 4Lsr15 3Ir18 3Ir18 4Ss3 4Tr31 » = 4Ss3, prof. 0
    (0x308a2fdd28f62c98, "2r17"), // « 4Lsr14 4Lr37 2r17 4Lsr11 4Ss8 » = 2r17, prof. 0
    (0x512508c1fd4233fe, "3Ir13"), // « 4Lsr14 4Lr37 4Lr17 4Lsr12 3Ir18 » = 3Ir13, prof. 0
    (0xe2ac8671cb9edbb4, "4S7"),  // « 4Lsr14 4Lr37 4Lr17 4Lsr12 3Lr27 » = 4S7, prof. 0
    (0xe4565869cd36e4ea, "4Lsr14"), // « 3Lr23 4Lr14 4Lsr17 » = 4Lsr14, prof. 0
    (0x3e497d816949c862, "4Tr36"), // « 3Lr23 4Lr38 3Ir14 3Ir18 2r18 3Lr26 4S2 » = 4Tr36, prof. 0
    (0x1f39b1410a65b0f6, "14"),   // « 3Lr23 4Lr38 3Ir14 3Ir18 2r18 3Lr26 4Ssr11 » = 14, prof. 0
    (0xab98aa567aff5300, "4Lr33"), // « 4Lr35 3Ir15 2r16 2r16 4Lr38 » = 4Lr33, prof. 0
    (0xb955e6f3510a403e, "4Lr35"), // « 4Lr38 4Lsr15 4S4 » = 4Lr35, prof. 0
    (0x7232265f9493a2a1, "3Lr32"), // « 4Tr21 4Lr38 3Lr12 » = 3Lr32, prof. 0
    (0xebc20ce712eccd3e, "3Ir18"), // « 4Tr22 4Tr27 3Ir13 3Ir18 4Tr31 » = 3Ir18, prof. 0
    (0x7d78b3f18dff0e84, "4Lsr12"), // « 4Lsr14 » = 4Lsr12, prof. 0
    (0x627f10ffc4add7ef, "4Lr31"), // « 4Lr33 3Ir13 4Lsr15 » = 4Lr31, prof. 0
    (0x73840f052e8c0684, "4Lsr36"), // « 4Lr34 4Lsr16 » = 4Lsr36, prof. 0
    (0xa200910fdfb8ef64, "2r17"), // « 4Lr34 3Ir14 3Ir15 4Lsr12 4Lr14 3Lr34 4Tr27 4Tr37 3L1 2r16 » = 2r17, prof. 0
    (0x6319c3ec0ae7da5e, "15"),   // « 4Tr24 4Lsr11 4Lsr31 4Lsr18 4Lr31 2r11 3Ir15 » = 15, prof. 0
];
