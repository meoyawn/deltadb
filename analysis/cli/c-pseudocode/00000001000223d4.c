// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x1000223d4

unsigned long __RNvCs40CL2fjZNU_5delta4main(void)
{
  long *v1; // x8
  int v2; // w8 | w9
  char v3 [16]; // q0 | stack - 0x510 | stack - 0x617 | stack - 0x618 | stack - 0x61f | stack - 0x620
  char v4 [16]; // q1 | stack - 0x510 | stack - 0x617 | stack - 0x618 | stack - 0x61f | stack - 0x620
  char v5 [16]; // q1 | stack - 0x510 | stack - 0x617 | stack - 0x618 | stack - 0x61f | stack - 0x620 | stack - 0x630 | x1:x0
  char v6 [16]; // q0 | stack - 0x500 | stack - 0x5f5 | stack - 0x5f6 | stack - 0x5f8 | stack - 0x5ff | stack - 0x600
  char v7 [16]; // d1 | q0 | stack - 0x4f8 | stack - 0x4ff | stack - 0x500 | stack - 0x5ff | stack - 0x600 | stack - 0x698
  char v8 [16]; // q0 | q1 | stack - 0x4ef | stack - 0x4f0 | stack - 0x4f8 | stack - 0x620 | stack - 0x6e8 | stack - 0x6f0 | stack - 0x718 | stack - 0x738 | stack - 0xe0 | x19 | x20 | x25 | x8 | x9
  char v9 [16]; // d1 | q1 | stack - 0x4e5 | stack - 0x4e6 | stack - 0x4e8 | stack - 0x4ef | stack - 0x4f0 | stack - 0x688
  char v10 [16]; // q1 | stack - 0x190 | stack - 0x1df | stack - 0x1e0
  char v11 [16]; // q0 | stack - 0x180 | stack - 0x1d5 | stack - 0x1d6 | stack - 0x1d7 | stack - 0x1d8
  char v12 [16]; // d0 | q0 | stack - 0x198 | stack - 0x1a0 | stack - 0x50f
  char v13 [16]; // q0 | stack - 0x4d8 | stack - 0x520 | stack - 0x5f8 | stack - 0x628 | stack - 0x630 | stack - 0x6c8 | stack - 0x6cd | stack - 0x6ce | stack - 0x6cf | stack - 0x6d0 | stack - 0x724 | stack - 0x748 | stack - 0xe0 | stack - 0xee | stack - 0xef | stack - 0xf0 | w19 | w24 | w26 | w28 | w8 | x10 | x20 | x8 | x9
  char v14 [16]; // q0 | stack - 0x150 | stack - 0x618 | stack - 0x97 | stack - 0x98 | stack - 0x9f | stack - 0xa0 | x8
  char v15 [16]; // stack - 0x518
  char v16; // stack - 0x730 | w8
  long *******v17; // stack - 0x630 | stack - 0x6f8 | stack - 0xb0 | x0 | x19 | x25
  bool v18; // tmp
  char v19 [8]; // stack - 0x630 | x28
  char v20 [8]; // stack - 0x630 | stack - 0x708 | x1 | x8
  undefined8 v21; // stack - 0x518 | x24
  unsigned long v22; // stack - 0x190 | x19 | x20
  long v23; // stack - 0x6d8 | stack - 0x748 | stack - 0xe0 | x8 | x9
  long *******v24; // tmp
  char v25 [16]; // d0 | q0 | q1 | stack - 0x108 | stack - 0x158 | stack - 0x520 | stack - 0x617 | stack - 0x618 | stack - 0x61f | stack - 0x620 | stack - 0x628 | stack - 0x630 | stack - 0xc8 | stack - 0xe8 | stack - 0xf0 | x0 | x1 | x20 | x22 | x23 | x24 | x8 | x9
  char v26 [8]; // q0 | q1 | stack - 0x520 | stack - 0x630 | stack - 0x708 | x0 | x1 | x20 | x28 | x8
  unsigned long v27; // d0 | stack - 0x560 | stack - 0x61f | x8 | x9
  long ******v28; // stack - 0x110 | w8 | x1
  char *v29; // d0 | stack - 0x210 | stack - 0x520 | x0 | x19 | x28 | x8 | x9
  long v30; // d0 | stack - 0x1a0 | x1
  long *******v31; // d1 | stack - 0x630 | stack - 0x700 | x19 | x8 | x9
  long ******v32; // stack - 0x160 | x1 | x8
  long *******v33; // stack - 0x620 | stack - 0x630 | stack - 0xb0 | x19 | x22 | x8
  long *******v34; // stack - 0xd0 | x1 | x25 | x8
  long *******v35; // d0 | q0 | q1 | stack - 0x508 | stack - 0x618
  long *******v36; // stack - 0x1c0 | x1
  char v37 [24]; // stack - 0x130
  long *****v38; // stack - 0x738 | stack - 0xc8 | x8
  char v39; // stack - 0x200 | stack - 0x510 | stack - 0x610 | stack - 0x620 | w8
  unsigned long v40; // stack - 0xee | stack - 0xef | stack - 0xf0 | w8
  long ******v41; // q1 | stack - 0x625 | stack - 0x626 | stack - 0x627 | stack - 0x628 | stack - 0x630 | stack - 0x6f8 | stack - 0x710 | stack - 0x720 | stack - 0x724 | stack - 0x730 | stack - 0x740 | stack - 0x748 | stack - 0x74c | stack - 0xa8 | w19 | w21 | w24 | w25 | w26 | w27 | w28 | w8 | x19 | x22 | x23 | x25 | x26 | x8 | x9
  char v42; // stack - 0x4f0 | stack - 0x98
  long *******v43; // stack - 0x158 | x0 | x25 | x8
  char v44 [16]; // stack - 0x6d8 | stack - 0x6e0 | stack - 0x720 | stack - 0x748 | stack - 0xe0 | x20 | x8 | x9
  bool v45; // tmpzr | zr
  unsigned int v46; // w0
  unsigned long v47; // stack - 0x520 | stack - 0x630 | stack - 0x718 | x0 | x19 | x2 | x25 | x26
  unsigned long *v48; // stack - 0x610 | stack - 0xc0 | x0 | x19 | x26 | x8
  long *******v49; // stack - 0x108 | stack - 0x1b8 | stack - 0x608 | stack - 0x628 | stack - 0x6f0 | stack - 0x6f8 | stack - 0x700 | stack - 0x708 | stack - 0x730 | stack - 0xa8 | stack - 0xb0 | stack - 0xe8 | x0 | x1 | x11 | x19 | x20 | x22 | x25 | x8 | x9
  undefined8 v50; // stack - 0x630 | x0
  long *******v51; // stack - 0x210 | stack - 0x708 | stack - 0x710 | stack - 0xb0 | x0 | x19 | x22 | x24 | x25 | x8
  long ******v52; // stack - 0x110 | stack - 0x160 | stack - 0x210 | x0 | x1
  long v53; // stack - 0x520 | stack - 0x6e8 | stack - 0x6f0 | stack - 0x738 | stack - 0xe0 | x0 | x1 | x20 | x24 | x26 | x8 | x9
  char *v54; // x1
  unsigned char v55; // stack - 0x628 | stack - 0x6d0 | stack - 0x724 | w19 | w2 | w8
  unsigned long v56; // stack - 0x198 | x19 | x2 | x24 | x25 | x26
  char v57; // stack - 0x628 | stack - 0x730 | w8
  long *******v58; // stack - 0x1b8 | stack - 0x6c0 | stack - 0x6d8 | stack - 0x6e0 | stack - 0x740 | stack - 0xe8 | x10 | x25 | x8 | x9
  long v59; // stack - 0x150 | stack - 0x1b0 | stack - 0x520 | stack - 0x6e0 | stack - 0x6e8 | stack - 0xe0 | x1 | x20 | x23 | x8 | x9
  long *****v60; // x8
  unsigned long v61; // x8 | x9
  char v62; // stack - 0x610 | w19
  unsigned long v63; // stack - 0x100 | stack - 0x520 | stack - 0x630 | stack - 0x6c8 | x0 | x19 | x20 | x25 | x8 | x9
  char v64; // stack - 0x628 | w21
  long *******v65; // stack - 0x708 | stack - 0xd0 | x1 | x21 | x24
  long ******v66; // stack - 0x700 | x22
  char *v67; // stack - 0x6e8 | x23
  unsigned char v68; // stack - 0x628 | stack - 0x6cd | w24
  long *******v69; // stack - 0x6d8 | stack - 0x6f8 | stack - 0x708 | stack - 0x740 | stack - 0xe8 | x0 | x20 | x24 | x25 | x26 | x9
  char v70; // stack - 0x628 | stack - 0x74c | w25
  long *******v71; // stack - 0x108 | stack - 0x608 | stack - 0x620 | stack - 0x628 | stack - 0x6f8 | stack - 0x700 | stack - 0x718 | stack - 0x730 | stack - 0xa8 | stack - 0xd0 | stack - 0xe8 | x0 | x1 | x19 | x20 | x24 | x25 | x28 | x8 | x9
  unsigned char v72; // stack - 0x628 | stack - 0x6ce | w26
  unsigned char v73; // stack - 0x628 | stack - 0x63f | w27
  unsigned char v74; // stack - 0x628 | stack - 0x6cf | w28
  char v75; // stack - 0x625 | stack - 0x74c
  char v76; // stack - 0x626 | stack - 0x748
  unsigned long v77; // stack - 0x600 | stack - 0x627 | stack - 0x740 | x8
  long *****v78; // stack - 0x618 | stack - 0x738 | x9
  long *******v79; // stack - 0x6f0 | stack - 0x730 | stack - 0xe8 | x0 | x10 | x11 | x25 | x8 | x9
  unsigned char v80; // stack - 0x628 | stack - 0x724 | w19
  unsigned long v81; // stack - 0x6d8 | stack - 0x720 | x8
  unsigned long v82; // stack - 0x6f0 | stack - 0x718 | x25 | x9
  long *******v83; // stack - 0x6e0 | stack - 0x710 | x10 | x25 | x8
  long *******v84; // stack - 0x708 | x24 | x25 | x8
  long *******v85; // q0 | q1 | stack - 0x628 | stack - 0x6f8
  long *******v86; // d1 | stack - 0x5f0 | stack - 0x6c0 | x25 | x9
  long *******v87; // q1 | stack - 0x5e8 | stack - 0x6b8
  long *******v88; // d0 | stack - 0x5e0 | stack - 0x6b0
  long v89; // d1 | q0 | stack - 0x5d8 | stack - 0x6a8 | w8 | x8
  long *******v90; // d0 | stack - 0x5d0 | stack - 0x6a0
  long *******v91; // d0 | q1 | stack - 0x4e0 | stack - 0x5a8 | stack - 0x5e0 | stack - 0x678
  long v92; // d0 | q0 | stack - 0x4d8 | stack - 0x5a0 | stack - 0x5d8 | stack - 0x670
  long *******v93; // d1 | q0 | stack - 0x4d0 | stack - 0x598 | stack - 0x5d0 | stack - 0x668
  long v94; // d0 | q1 | stack - 0x4c8 | stack - 0x590 | stack - 0x5c8 | stack - 0x660
  long *******v95; // d0 | q0 | stack - 0x4c0 | stack - 0x588 | stack - 0x5c0 | stack - 0x658
  long v96; // d1 | q0 | stack - 0x4b8 | stack - 0x580 | stack - 0x5b8 | stack - 0x650
  long *******v97; // q1 | stack - 0x4b0 | stack - 0x578 | stack - 0x5b0 | stack - 0x648 | x8
  char v98; // stack - 0x628 | stack - 0x640 | w21
  unsigned char v99; // stack - 0x628 | stack - 0x63f | w27
  undefined6 v100; // stack - 0x63e
  char v101; // stack - 0x510 | stack - 0x620 | stack - 0xa0 | w8
  undefined7 v102; // stack - 0x50f | stack - 0x61f
  char v103; // stack - 0x510 | stack - 0x618 | stack - 0xa0
  undefined7 v104; // stack - 0x50f | stack - 0x617 | stack - 0x9f
  char v105; // stack - 0x500 | stack - 0x610 | stack - 0x98 | w19
  char v106; // stack - 0x60f | stack - 0x738
  unsigned int v107; // stack - 0x118 | stack - 0x168 | stack - 0x60e | w11 | w8
  unsigned short v108; // stack - 0x114 | stack - 0x164 | stack - 0x60a | w11 | w8
  char v109; // stack - 0x500 | stack - 0x608 | stack - 0x90
  undefined7 v110; // stack - 0x4ff | stack - 0x548 | stack - 0x607 | stack - 0x87 | stack - 0x8f
  char v111; // stack - 0x4f0 | stack - 0x541 | stack - 0x600 | stack - 0x80 | stack - 0x88
  undefined7 v112; // stack - 0x4ef | stack - 0x540 | stack - 0x5ff | stack - 0x7f | stack - 0x87
  unsigned short v113; // stack - 0x4e8 | stack - 0x5f8 | stack - 0x78 | w10
  char v114; // stack - 0x4e6 | stack - 0x5f6 | stack - 0x76 | w9
  undefined5 v115; // stack - 0x4e5 | stack - 0x5f5
  long *******v116; // d1 | stack - 0x4e0 | stack - 0x4f0 | stack - 0x5f0 | stack - 0x6c0
  long v117; // d1 | q1 | stack - 0x4e8 | stack - 0x5e8 | stack - 0x6b8 | stack - 0x6c0
  long *******v118; // d0 | q1 | stack - 0x4d0 | stack - 0x5e0 | stack - 0x6b0 | stack - 0x6b8
  long v119; // q0 | stack - 0x4c8 | stack - 0x5d8 | stack - 0x6a8
  long *******v120; // d0 | d1 | stack - 0x4c0 | stack - 0x5d0 | stack - 0x6a0
  long v121; // q0 | q1 | stack - 0x4b8 | stack - 0x5c8 | stack - 0x698
  long *******v122; // d0 | d1 | stack - 0x4b0 | stack - 0x5c0
  long v123; // q0 | q1 | stack - 0x4a8 | stack - 0x5b8 | stack - 0x688
  long *******v124; // d1 | stack - 0x4a0 | stack - 0x5b0 | x8 | x9
  long *******v125; // q1 | stack - 0x5a8 | stack - 0x678
  long v126; // d0 | stack - 0x5a0 | stack - 0x670
  long *******v127; // q0 | stack - 0x598 | stack - 0x668
  long v128; // d0 | stack - 0x590 | stack - 0x660
  long *******v129; // q0 | stack - 0x588 | stack - 0x658
  long v130; // d1 | stack - 0x580 | stack - 0x650
  long *******v131; // q1 | stack - 0x578 | stack - 0x648
  unsigned long v132; // stack - 0x570 | x8
  unsigned long v133; // q0 | stack - 0x558 | stack - 0x617 | x9
  unsigned long v134; // d1 | stack - 0x550 | stack - 0x60f
  undefined7 v135; // stack - 0x548 | stack - 0x87
  char v136; // stack - 0x541 | stack - 0x80
  undefined7 v137; // stack - 0x540 | stack - 0x7f
  long v138; // stack - 0x530 | x9
  undefined7 v139; // stack - 0x50f | stack - 0x61f
  char v140; // stack - 0x500 | stack - 0x600 | stack - 0x610
  undefined7 v141; // stack - 0x4ff | stack - 0x5ff
  unsigned long v142; // q0 | q1 | stack - 0x4f8 | stack - 0x600 | stack - 0x608
  char v143; // stack - 0x181 | stack - 0x1e0 | stack - 0x4f0 | stack - 0x600
  undefined7 v144; // stack - 0x180 | stack - 0x1df | stack - 0x4ef | stack - 0x5ff
  unsigned short v145; // stack - 0x4e8 | stack - 0x5f8 | w11
  char v146; // stack - 0x1d6 | stack - 0x4e6 | stack - 0x5f6 | w10
  undefined5 v147; // stack - 0x4e5 | stack - 0x5f5
  long *******v148; // d0 | d1 | stack - 0x4e0 | stack - 0x5e0 | stack - 0x5f0 | stack - 0x6c0
  long v149; // q0 | q1 | stack - 0x4d8 | stack - 0x5d8 | stack - 0x6d0 | stack - 0x80 | x9
  long *******v150; // d0 | d1 | stack - 0x4d0 | stack - 0x5d0 | stack - 0x5e0 | stack - 0x6b0
  long v151; // q0 | q1 | stack - 0x4c8 | stack - 0x5c8 | stack - 0x5d8 | stack - 0x6a8
  long *******v152; // d0 | d1 | stack - 0x4c0 | stack - 0x5c0 | stack - 0x5d0 | stack - 0x6a0
  long v153; // q0 | q1 | stack - 0x4b8 | stack - 0x5b8 | stack - 0x5c8 | stack - 0x698
  long *******v154; // d0 | d1 | stack - 0x4b0 | stack - 0x5b0 | stack - 0x5c0 | x8
  long v155; // q0 | q1 | stack - 0x4a8 | stack - 0x5b8 | stack - 0x688
  long *******v156; // d1 | stack - 0x4a0 | stack - 0x5b0 | x9
  long *******v157; // q1 | stack - 0x498 | stack - 0x5a8 | stack - 0x678
  long v158; // d0 | stack - 0x490 | stack - 0x5a0 | stack - 0x670
  long *******v159; // q0 | stack - 0x488 | stack - 0x598 | stack - 0x668
  long v160; // d0 | stack - 0x480 | stack - 0x590 | stack - 0x660
  long *******v161; // q0 | stack - 0x478 | stack - 0x588 | stack - 0x658
  long v162; // d1 | stack - 0x470 | stack - 0x580 | stack - 0x650
  long *******v163; // q1 | stack - 0x468 | stack - 0x578 | stack - 0x648
  unsigned long v164; // stack - 0x460 | stack - 0x570 | x8
  long *******v165; // q0 | stack - 0x1b8 | stack - 0x208 | stack - 0x518 | stack - 0x710 | x0 | x25 | x8
  char v166; // stack - 0x200 | w8
  undefined7 v167; // stack - 0x1ff
  char v168; // stack - 0x1f8
  undefined7 v169; // stack - 0x1f7
  char v170; // stack - 0x1f0
  undefined7 v171; // stack - 0x1ef
  char v172; // stack - 0x1e8
  undefined7 v173; // stack - 0x1e7
  char v174; // stack - 0x1e0
  undefined7 v175; // stack - 0x1df
  char v176; // stack - 0x1d8 | w9
  char v177; // stack - 0x1d7 | w8
  char v178; // stack - 0x1d6 | w10
  char v179 [13]; // stack - 0x1d5
  unsigned long v180; // stack - 0x1c8 | x9
  long *******v181; // stack - 0x1b8 | x8
  long v182; // stack - 0x1b0 | x8
  unsigned long v183; // q0 | stack - 0x198 | x19 | x2 | x24 | x26
  unsigned long v184; // d1 | stack - 0x190 | x19 | x20
  undefined7 v185; // stack - 0x188 | stack - 0x1e7
  char v186; // stack - 0x181 | stack - 0x1e0
  undefined7 v187; // stack - 0x180 | stack - 0x1df
  undefined9 v188; // stack - 0x179
  unsigned long v189; // stack - 0x170 | stack - 0x1c8 | x9
  unsigned int v190; // stack - 0x118 | stack - 0x168 | w8
  unsigned short v191; // stack - 0x114 | stack - 0x164 | w8
  unsigned long v192; // d1 | stack - 0x140 | stack - 0x608
  unsigned long v193; // q1 | stack - 0x138 | stack - 0x600
  unsigned int v194; // stack - 0x10e | stack - 0x118 | stack - 0x168 | w8
  unsigned short v195; // stack - 0x10a | stack - 0x114 | stack - 0x164 | w8
  long *******v196; // stack - 0x108 | x0 | x25 | x8
  unsigned long v197; // stack - 0x100 | x8
  long *******v198; // stack - 0x620 | stack - 0x6d8 | stack - 0x6e0 | stack - 0x6f0 | stack - 0x730 | stack - 0x740 | stack - 0xb0 | stack - 0xe8 | x0 | x10 | x11 | x19 | x20 | x22 | x25 | x8 | x9
  long v199; // stack - 0x618 | stack - 0x6d0 | stack - 0x6d8 | stack - 0x6e8 | stack - 0x6f0 | stack - 0x738 | stack - 0x748 | stack - 0xa0 | stack - 0xe0 | x10 | x19 | x20 | x8 | x9
  unsigned long *v200; // stack - 0xc0 | x19 | x8
  long *******v201; // q0 | stack - 0x628 | stack - 0x630 | stack - 0xa8 | x25 | x26 | x8 | x9
  char v202; // stack - 0xa0 | w8
  undefined7 v203; // stack - 0x9f
  undefined7 v204; // stack - 0x4ef | stack - 0x97
  char v205; // stack - 0x90
  undefined7 v206; // stack - 0x8f
  char v207; // stack - 0x88
  undefined7 v208; // stack - 0x87
  char v209; // stack - 0x80
  undefined7 v210; // stack - 0x7f
  unsigned short v211; // stack - 0x78 | w10 | w8
  char v212; // stack - 0x76 | w9
  
  v75 = 0;
  v70 = v75;
  v75 = 0;
  __RNvXs6_Cs40CL2fjZNU_5deltaNtB5_7OptionsNtNtCs8oSmXJFo3OY_12clap_builder6derive14CommandFactory7command(v25);
  __RNvNtCs82bWklYMk3w_3std3env7args_os(v26);
  __RINvMNtNtCs8oSmXJFo3OY_12clap_builder7builder7commandNtB3_7Command16get_matches_fromNtNtCs82bWklYMk3w_3std3env6ArgsOsNtNtNtB1o_3ffi6os_str8OsStringECs40CL2fjZNU_5delta(&v27,v25,v26);
  v64 = '\x06';
  __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringECs40CL2fjZNU_5delta(v26,&v27,s_10067c620,6);
  v29 = s_10067c620;
  v165 = (void *)0x6;
  if (*(unsigned long *)v26 != 2) { // branch-flip
    memcpy(&v5[1],&v102,7);
    v5[0] = v101;
    v5[8] = v103;
    memcpy(&v5[9],&v104,7);
    memcpy(&v25,&v26,0x10);
    v35 = SUB168(*(unsigned __int128 *)v5,8);
    v139 = v102;
    v39 = v101;
    v141 = (undefined7)(CONCAT26(v108,CONCAT42(v107,CONCAT11(v106,v105))) >> 8);
    v140 = v105;
    v31 = (long *******)&v29;
    v85 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
    *(unsigned long *)&v8[8] = (unsigned long)__RNvXs0_NtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB5_12MatchesErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    *(unsigned long *)v8 = (unsigned long)v25;
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10072c5ef,&v31,0x10075f140);
    v55 = v80;
label_1000242d0:
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v32,&v31,(char *)0x10067c8f2,5);
    __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v40,(char *)0x10067c8f2,5,&v32);
    v49 = (long *******)CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
    if (v49 != (long *******)0xffffffffffffffff) { // branch-flip
      v71 = v198;
      __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v32,&v31,(char *)0x10067d6a5,6);
      __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v42,(char *)0x10067d6a5,6,&v32);
      v203 = (undefined7)((unsigned long)v199 >> 8);
      v202 = v199;
    }
    else {
      v71 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,(char *)0x10067d66e,0x37);
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v31);
    if (v28)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v196,v28,1);
    if (v49 == (long *******)0xffffffffffffffff) goto label_100023e30;
    v108 = (unsigned short)((undefined7)v204 >> 0x28);
    v107 = (unsigned int)((undefined7)v204 >> 8);
    v106 = (char)v204;
    v105 = v42;
    v104 = v203;
    v103 = v202;
    v110 = v206;
    v109 = v205;
    v112 = v208;
    v111 = v207;
    *(unsigned long *)v26 = 0x8000000000000019;
label_100024e0c:
    v41 = (void *)v49;
    v102 = (undefined7)((unsigned long)v71 >> 8);
    v101 = (char)v71;
    v63 = (unsigned long)*(unsigned long *)v26;
label_100022bfc:
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v30);
    if (v36)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v181,v36,1);
    v51 = (long *******)v41;
    if (v63 == 0xffffffffffffffff) goto label_100024fe0;
    v148 = v118;
    v149 = v119;
    v150 = v120;
    v151 = v121;
    v152 = v122;
    v153 = v123;
    v154 = v124;
    memcpy(&v25[1],&v102,7);
    v25[0] = v101;
    memcpy(&v25[9],&v104,7);
    v25[8] = v103;
    v35 = (long *******)CONCAT71(v110,v109);
    v139 = (undefined7)(CONCAT26(v108,CONCAT42(v107,CONCAT11(v106,v105))) >> 8);
    v39 = v105;
    memcpy(&v6[1],&v112,7);
    v6[0] = v111;
    *(unsigned short *)&v6[8] = v113;
    v6[10] = v114;
    memcpy(&v6[0xb],&v115,5);
    v142 = SUB168(*(unsigned __int128 *)v6,8);
    v141 = v112;
    v140 = v111;
    v144 = (undefined7)((unsigned long)v116 >> 8);
    v143 = (char)v116;
    v147 = (undefined5)((unsigned long)v117 >> 0x18);
    v146 = (char)((unsigned long)v117 >> 0x10);
    v145 = (unsigned short)v117;
    v58 = (long *******)v41;
    v98 = v64;
  }
  else {
    v66 = (long ******)v41;
    v65 = (long *******)CONCAT71(v102,v101);
    v47 = CONCAT71(v104,v103);
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(v26,&v27,(char *)0x10067c626,0xb);
    v29 = (char *)0x10067c626;
    v165 = (void *)0xb;
    if (*(unsigned long *)v26 != 2) goto label_100023ccc;
    v64 = (char)v41;
    v84 = v65;
    if ((char)v41 == '\x02') {
      v54 = "the following required argument was not provided: no_activatethe following required argument was not provided: jsonthe following required argument was not provided: threadthe following required argument was not provided: subagentsthe following required argument was not provided: cursorthe following required argument was not provided: ownerthe following required argument was not provided: formatthe following required argument was not provided: currentthe following required argument was not provided: visibilitythe following required argument was not provided: forcethe following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n";
      v47 = 0x3d;
label_100024f5c:
      v51 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,v54,v47);
      goto label_100024f64;
    }
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(v26,&v27,"jsonstubListNodeRootseed",4);
    v29 = "jsonstubListNodeRootseed";
    v165 = (void *)0x4;
    if (*(unsigned long *)v26 != 2) goto label_100023ccc;
    v73 = (unsigned char)v41;
    if ((unsigned char)v41 == 2) {
      v54 = "the following required argument was not provided: jsonthe following required argument was not provided: threadthe following required argument was not provided: subagentsthe following required argument was not provided: cursorthe following required argument was not provided: ownerthe following required argument was not provided: formatthe following required argument was not provided: currentthe following required argument was not provided: visibilitythe following required argument was not provided: forcethe following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n";
      v47 = 0x36;
      goto label_100024f5c;
    }
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(v26,&v27,"devtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",3);
    v29 = "devtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n";
    v165 = (void *)0x3;
    if (*(unsigned long *)v26 != 2) goto label_100023ccc;
    v55 = (unsigned char)v41;
    if ((unsigned char)v41 == 2) {
      v54 = (char *)0x10067c6d1;
      v47 = 0x35;
      goto label_100024f5c;
    }
    v67 = "trunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n";
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(v26,&v27,"trunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",5);
    v29 = "trunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n";
    v165 = (void *)0x5;
    if (*(unsigned long *)v26 != 2) goto label_100023ccc;
    v74 = (unsigned char)v41;
    if ((unsigned char)v41 == 2) {
      v54 = (char *)0x10067c706;
      v47 = 0x37;
      goto label_100024f5c;
    }
    v67 = "stable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n";
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(v26,&v27,"stable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",6);
    v29 = "stable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n";
    v165 = (void *)0x6;
    if (*(unsigned long *)v26 != 2) goto label_100023ccc;
    v72 = (unsigned char)v41;
    if ((unsigned char)v41 == 2) {
      v54 = (char *)0x10067c73d;
      v47 = 0x38;
      goto label_100024f5c;
    }
    v67 = (char *)0x10067c775;
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCs82bWklYMk3w_3std4path7PathBufECs40CL2fjZNU_5delta(v26,&v27,(char *)0x10067c775,0xc);
    v29 = (char *)0x10067c775;
    v165 = (void *)0xc;
    if (*(unsigned long *)v26 != 2) {
label_100023ccc:
      memcpy(&v4[1],&v102,7);
      v4[0] = v101;
      v4[8] = v103;
      memcpy(&v4[9],&v104,7);
      memcpy(&v25,&v26,0x10);
      v35 = SUB168(*(unsigned __int128 *)v4,8);
      v139 = v102;
      v39 = v101;
      v141 = (undefined7)(CONCAT26(v108,CONCAT42(v107,CONCAT11(v106,v105))) >> 8);
      v140 = v105;
      v31 = (long *******)&v29;
      v85 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      *(unsigned long *)&v8[8] = (unsigned long)__RNvXs0_NtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB5_12MatchesErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      *(unsigned long *)v8 = (unsigned long)v25;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10072c5ef,&v31,0x10075f140);
      v69 = v65;
label_100023d14:
      v68 = (unsigned char)v69;
      v71 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(10,(char *)0x10067c911,0x31);
label_10002472c:
      v59 = CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
      if ((v59 != -1) && (v59))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v198,v59,1);
      v55 = v80;
label_10002474c:
      v41 = (void *)v71;
      v63 = 0xffffffffffffffff;
      goto label_100022bfc;
    }
    v67 = (char *)v41;
    v51 = (long *******)CONCAT71(v102,v101);
    v81 = CONCAT71(v104,v103);
    v49 = (long *******)0x10067c781;
    v71 = (long *******)0x10067c781;
    __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(v26,&v27,(char *)0x10067c781,9);
    v29 = (char *)0x10067c781;
    v165 = (void *)0x9;
    v82 = v47;
    v83 = v51;
    if (*(unsigned long *)v26 != 2) goto label_100023ccc;
    v68 = (unsigned char)v41;
    v69 = (long *******)(unsigned long)(unsigned char)v41;
    if ((unsigned char)v41 == 2) goto label_100024f94;
    if (v67 == (char *)0xfffffffffffffffe) goto label_100024f64;
    v48 = &v28;
    v98 = v64;
    if (v138) {
      v1 = *(long **)(v138 + 8);
      v59 = *(long *)(v138 + 0x10);
      v63 = 0xffffffffffffffff;
      v58 = v49;
      if (4 <= v59) {
        if (v59 != 4) { // branch-flip
          if (v59 != 8) { // branch-flip
            if ((v59 == 6) && ((*(int *)v1 == 0x6d656164 && ((short *)v1)[2] == 0x6e6f || (*(int *)v1 == 0x65726874 && ((short *)v1)[2] == 0x6461)))) goto label_100022774;
          }
          else if (*v1 == 0x656572746b726f77) goto label_100022774;
        }
        else if ((*(int *)v1 == 0x68747561) || (*(int *)v1 == 0x6e65706f)) goto label_100022774;
        goto label_100022c50;
      }
      if (v59 == 2) {
        if (*(short *)v1 == 0x6264) goto label_100022774;
        goto label_100022c50;
      }
      v58 = v71;
      if ((v59 != 3) || (((*(short *)v1 != 0x726f || ((char *)v1)[2] != 'g' && (*(short *)v1 != 0x636d || ((char *)v1)[2] != 'p')) && (v58 = v49, *(short *)v1 != 0x6c63 || ((char *)v1)[2] != 'i')))) goto label_100022c50;
label_100022774:
      __RNvMs_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB4_10ArgMatches17remove_subcommand(&v29,&v27);
      if ((long *******)v29 == (long *******)0xffffffffffffffff) goto label_100024fc8;
      v36 = (long *******)v29;
      v181 = (long *******)v165;
      v182 = CONCAT71(v167,v166);
      v30 = CONCAT71(v169,v168);
      v183 = CONCAT71(v171,v170);
      v184 = CONCAT71(v173,v172);
      v10[8] = v174;
      *(unsigned long *)v10 = v184;
      memcpy(&v10[9],&v175,7);
      v186 = (char)((undefined7)v175 >> 0x30);
      v185 = SUB167(*(unsigned __int128 *)v10,8);
      v11[1] = v177;
      v11[0] = v176;
      v11[2] = v178;
      memcpy(&v11[3],&v179,0xd);
      v188 = SUB139(v179._0_13_,4);
      v187 = SUB167(*(unsigned __int128 *)v11,0);
      v189 = v180;
      v59 = v182;
      if (v182 == 6) {
        v58 = (long *******)v165;
        if (*(int *)v165 == 0x6d656164 && ((short *)v165)[2] == 0x6e6f) {
          if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v30,1,0)) {
            v59 = v182;
            goto label_100022844;
          }
          __RNvMs_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB4_10ArgMatches17remove_subcommand(v25,&v30);
          if ((long ******)*(unsigned long *)v25 != (long ******)0xffffffffffffffff) { // branch-flip
            v32 = (long ******)*(unsigned long *)v25;
            v43 = (void *)*(unsigned long *)&v25[8];
            v59 = CONCAT71(v139,v39);
            *(unsigned long *)v14 = v59;
            v85 = (long *******)CONCAT71(v141,v140);
            v8[8] = v143;
            *(unsigned long *)v8 = v142;
            memcpy(&v8[9],&v144,7);
            v31 = (long *******)v35;
            *(unsigned long *)v13 = v149;
            if (v59 != 5) { // branch-flip
label_1000229a0:
              if (v59 == 4) {
                if (*(int *)v43 != 0x706f7473) goto label_100022a1c;
                v70 = 1;
                if (!__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0)) goto label_100024210;
                v59 = *(unsigned long *)v14;
              }
              if (((v59 == 6) && (*(int *)v43 == 0x74617473 && ((short *)v43)[2] == 0x7375)) && (!(__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0) & 1))) {
                v70 = 2;
label_100024210:
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v35);
                if (v32)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v43,v32,1);
                v63 = 0x8000000000000016;
                *(char *)&v41 = v70;
                *(unsigned long *)v26 = 0x8000000000000016;
                goto label_100022bfc;
              }
            }
            else if (*(int *)*(unsigned long *)&v25[8] == 0x72617473 && *(char *)(*(unsigned long *)&v25[8] + 4) == 't') {
              if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0)) {
                v59 = *(unsigned long *)v14;
                goto label_1000229a0;
              }
              v70 = 0;
              goto label_100024210;
            }
label_100022a1c:
            v34 = &v32;
            v38 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v33,0x10072c4f5,&v34);
            v71 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(2,&v33);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v35);
            if (!v32) goto label_100023e30;
            v49 = (long *******)v43;
            v52 = v32;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v52,1); // crossjump-dupe
          }
          else {
label_1000237bc:
            v71 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(10,(char *)0x10067c911,0x31);
          }
label_100023e30:
          v41 = (void *)v71;
          v63 = 0xffffffffffffffff;
          goto label_100022bfc;
        }
label_1000227f0:
        if (*(int *)v58 != 0x65726874 || ((short *)v58)[2] != 0x6461) goto label_100022bc0;
        if (!__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v30,1,0)) {
          __RNvXsB_Cs40CL2fjZNU_5deltaNtB5_13ThreadCommandNtNtCs8oSmXJFo3OY_12clap_builder6derive14FromArgMatches20from_arg_matches_mut(v25,&v30);
          if (*(unsigned long *)v25 != 0xffffffffffffffff) {
            v118 = v150;
            v119 = v151;
            v120 = v152;
            v121 = v153;
            v122 = v154;
            v123 = v155;
            v124 = v156;
            v102 = v139;
            v101 = v39;
            v104 = (undefined7)((unsigned long)v35 >> 8);
            v103 = (char)v35;
            v108 = (unsigned short)((undefined7)v141 >> 0x28);
            v107 = (unsigned int)((undefined7)v141 >> 8);
            v106 = (char)v141;
            v105 = v140;
            v110 = (undefined7)((unsigned long)v142 >> 8);
            v109 = v142;
            v115 = v147;
            v114 = v146;
            v113 = v145;
            v112 = v144;
            v111 = v143;
            v116 = v148;
            v117 = (long *******)v149;
          }
          memcpy(&v26,&v25,0x10);
          v63 = *(unsigned long *)v25;
          goto label_100022bfc;
        }
        v59 = v182;
label_100022b20:
        if (v59 != 8) {
label_100022b60:
          if (v59 != 4) goto label_100022b84;
          if (*(int *)v181 == 0x6e65706f) goto label_100022878;
          goto label_100022bc0;
        }
        if (*v181 != (long ******)0x656572746b726f77) goto label_100022bc0;
        if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v30,1,0)) {
          v59 = v182;
          goto label_100022b60;
        }
        __RNvMs_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB4_10ArgMatches17remove_subcommand(v25,&v30);
        if ((long ******)*(unsigned long *)v25 == (long ******)0xffffffffffffffff) goto label_100023c9c;
        v28 = (long ******)*(unsigned long *)v25;
        v196 = (long *******)*(unsigned long *)&v25[8];
        v197 = CONCAT71(v139,v39);
        v201 = (long *******)CONCAT71(v141,v140);
        v33 = (long *******)v35;
        v204 = v144;
        v42 = v143;
        v203 = (undefined7)((unsigned long)v142 >> 8);
        v202 = v142;
        v208 = (undefined7)((unsigned long)v148 >> 8);
        v207 = (char)v148;
        v206 = (undefined7)(CONCAT53(v147,CONCAT12(v146,v145)) >> 8);
        v205 = v145;
        v210 = (undefined7)((unsigned long)v149 >> 8);
        v209 = v149;
        v63 = v197;
        if (v197 != 6) {
label_100023afc:
          if (v63 != 5) { // branch-flip
label_100023b40:
            if (v63 == 6) {
              v49 = v196;
              goto label_100023b4c;
            }
label_100023b84:
            if (v63 == 4) {
              if (*(int *)v196 != 0x7473696c) goto label_100023c44;
              if (!__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v33,1,0)) {
                v49 = (long *******)0x8000000000000003;
                goto label_100024dbc;
              }
              v63 = v197;
            }
            if (v63 != 5) { // branch-flip
label_100023c00:
              if (((v63 != 7) || (*(int *)v196 != 0x6f6d6e75 || *(int *)((long)v196 + 3) != 0x746e756f)) || (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v33,1,0) & 1)) goto label_100023c44;
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v32,&v33,(char *)0x10067d80b,9);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v40,(char *)0x10067d80b,9,&v32);
              v49 = (long *******)CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
              v71 = v49;
              if (v49 != (long *******)0xffffffffffffffff) {
                v53 = v199;
                v79 = v198;
                __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCs82bWklYMk3w_3std4path7PathBufECs40CL2fjZNU_5delta(&v32,&v33,0x10067ba0f,9);
                __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v40,0x10067ba0f,9,&v32);
                v23 = v199;
                v58 = v198;
                v59 = CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
                if (v59 != -1) { // branch-flip
                  __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v32,&v33,"threaddb",6);
                  __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v40,"threaddb",6,&v32);
                  __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(&v32,&v33,(char *)0x10067c86d,5);
                  v46 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtCs40CL2fjZNU_5delta15RevertNoticeArgEEB1Q_((char *)0x10067c86d,5,&v32);
                  if ((v46 & 0xff) != 2) {
                    v13[1] = ((unsigned char *)&v40)[1];
                    v13[0] = (char)v40;
                    memcpy(&v13[2],(char *)&v40 + 2,6);
                    *(unsigned long *)&v13[8] = (unsigned long)v198;
                    v86 = (long *******)v199;
                    *(unsigned long *)&v8[8] = v59;
                    *(unsigned long *)v8 = v53;
                    *(unsigned long *)&v44[8] = v23;
                    *(unsigned long *)v44 = (unsigned long)v58;
                    v87 = (long *******)CONCAT71(SUB87(v87,1),(char)v46);
                    v71 = v79;
                    v31 = v49;
                    v85 = (void *)v79;
                    goto label_100024dbc;
                  }
                  v69 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,"the following required argument was not provided: forcethe following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0x37);
                  v85 = (void *)v69;
                  v53 = CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
                  v17 = (long *******)v85;
                  if (1 <= v53) {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v198,v53,1);
                    v17 = (long *******)v85;
                  }
label_100024a5c:
                  v71 = v49;
                  v49 = v17;
                  if (v59) {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v59,1);
                    v17 = (long *******)v85;
                    v49 = (long *******)v85;
                  }
                }
                else {
label_100024d88:
                  v69 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,(char *)0x10067d73b,0x3b);
                  v85 = (void *)v69;
                  v17 = v69;
                  v49 = (long *******)v85;
                }
                v85 = (void *)v49;
                if (v71) {
                  v85 = (void *)v17;
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v79,v71,1); // crossjump-dupe
                }
                goto label_100024db8;
              }
            }
            else {
label_100023bc8:
              if (*(int *)v196 != 0x6e756f6d || ((char *)v196)[4] != 't') goto label_100023c44;
              if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v33,1,0)) {
                v63 = v197;
                goto label_100023c00;
              }
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v32,&v33,(char *)0x10067d80b,9);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v40,(char *)0x10067d80b,9,&v32);
              v71 = (long *******)CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
              if (v71 != (long *******)0xffffffffffffffff) {
                v53 = v199;
                v79 = v198;
                __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCs82bWklYMk3w_3std4path7PathBufECs40CL2fjZNU_5delta(&v32,&v33,0x10067ba0f,9);
                __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v40,0x10067ba0f,9,&v32);
                v58 = v198;
                v59 = CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
                if (v59 == -1) goto label_100024d88;
                __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(&v32,&v33,(char *)0x10067d84f,0x11);
                v46 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtCs40CL2fjZNU_5delta15RevertNoticeArgEEB1Q_((char *)0x10067d84f,0x11,&v32);
                if ((v46 & 0xff) != 2) {
                  *(unsigned long *)&v8[8] = v53;
                  *(unsigned long *)v8 = (unsigned long)v79;
                  *(unsigned long *)&v44[8] = (unsigned long)v58;
                  *(unsigned long *)v44 = v59;
                  v49 = (long *******)0x8000000000000004;
                  v13[8] = (char)v46;
                  *(unsigned long *)v13 = v199;
                  v85 = (void *)v71;
                  goto label_100024dbc;
                }
                v69 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,(char *)0x10067d860,0x43);
                v85 = (void *)v69;
                v17 = (long *******)v85;
                v49 = v71;
                goto label_100024a5c;
              }
            }
            v54 = (char *)0x10067d814;
            v47 = 0x3b;
            v49 = v71;
          }
          else {
            if (*(int *)v196 != 0x6772656d || ((char *)v196)[4] != 'e') goto label_100023bc8;
            if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v33,1,0)) {
              v63 = v197;
              goto label_100023b40;
            }
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v32,&v33,(char *)0x10067c7d9,6);
            __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v40,(char *)0x10067c7d9,6,&v32);
            v71 = (long *******)CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
            if (v71 != (long *******)0xffffffffffffffff) {
              v53 = v199;
              v49 = v198;
              v79 = v198;
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v32,&v33,(char *)0x10067d776,0xb);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v40,(char *)0x10067d776,0xb,&v32);
              v69 = v198;
              v59 = CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
              if (v59 == -1) {
                v69 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,(char *)0x10067d781,0x3d);
                v85 = (void *)v69;
                if (v71) goto label_100024db0;
                goto label_100024db8;
              }
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v32,&v33,(char *)0x10067d7be,7);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v13[8],(char *)0x10067d7be,7,&v32);
              *(unsigned long *)&v8[8] = v53;
              *(unsigned long *)v8 = (unsigned long)v49;
              v49 = (long *******)0x8000000000000001;
              *(unsigned long *)&v44[8] = (unsigned long)v69;
              *(unsigned long *)v44 = v59;
              *(unsigned long *)v13 = v199;
              v85 = (void *)v71;
              goto label_100024dbc;
            }
            v54 = "the following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n";
            v47 = 0x38;
            v49 = (long *******)0xffffffffffffffff;
          }
          v71 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,v54,v47);
          v85 = (void *)v71;
label_100024dbc:
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v33);
          if (v28)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v196,v28,1);
          if (v49 != (long *******)0xffffffffffffffff) {
            v104 = SUB167(*(unsigned __int128 *)v8,1);
            v103 = SUB161(*(unsigned __int128 *)v8,0);
            v108 = SUB162(*(unsigned __int128 *)v8,0xe);
            v107 = SUB164(*(unsigned __int128 *)v8,10);
            v106 = SUB161(*(unsigned __int128 *)v8,9);
            v105 = SUB161(*(unsigned __int128 *)v8,8);
            v110 = SUB167(*(unsigned __int128 *)v44,1);
            v109 = SUB161(*(unsigned __int128 *)v44,0);
            v112 = SUB167(*(unsigned __int128 *)v44,9);
            v111 = SUB161(*(unsigned __int128 *)v44,8);
            v116 = SUB168(*(unsigned __int128 *)v13,8);
            v115 = SUB165(*(unsigned __int128 *)v13,3);
            v114 = SUB161(*(unsigned __int128 *)v13,2);
            v113 = SUB162(*(unsigned __int128 *)v13,0);
            v117 = v86;
            v118 = v87;
            *(unsigned long *)v26 = 0x800000000000001c;
            goto label_100024e0c;
          }
          goto label_100023cb4;
        }
        v49 = (long *******)*(unsigned long *)&v25[8];
        if (*(int *)*(unsigned long *)&v25[8] == 0x61747461 && *(short *)(*(unsigned long *)&v25[8] + 4) == 0x6863) {
          if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v33,1,0)) {
            v63 = v197;
            goto label_100023afc;
          }
          __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCs82bWklYMk3w_3std4path7PathBufECs40CL2fjZNU_5delta(&v32,&v33,0x10067ba0f,9);
          __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v40,0x10067ba0f,9,&v32);
          v71 = (long *******)CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
          if (v71 != (long *******)0xffffffffffffffff) { // branch-flip
            v53 = v199;
            v49 = v198;
            v79 = v198;
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v32,&v33,"threaddb",6);
            __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v40,"threaddb",6,&v32);
            v59 = CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
            if (v59 == -1) {
              v69 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,"the following required argument was not provided: threadthe following required argument was not provided: subagentsthe following required argument was not provided: cursorthe following required argument was not provided: ownerthe following required argument was not provided: formatthe following required argument was not provided: currentthe following required argument was not provided: visibilitythe following required argument was not provided: forcethe following required argument was not provided: sourcethe following required argument was not provided: revert_to_anchorthe following required argument was not provided: revert_noticethe following required argument was not provided: limitthe following required argument was not provided: case_sensitivethe following required argument was not provided: whole_wordsthe following required argument was not provided: scopethe following required argument was not provided: questiondelta db usersdelta opendelta cli opendeltafailed to check Delta app startup--database-dirauth waitdaemondaemon stopauth loginauth cancelauth logoutauth statusdevtrunkstable75dff9f48f574e4bd6b1faabb552a711e7ac8f9ditem count must be greater than 0reading credentials from stdin`--with-credentials` reads credentials from stdin; pipe the JSON document instead of typing it at a terminalDELTA_CURRENT_THREAD_IDcould not find this command\'s parent process; pass --owner-pidunexpected_resultcredential input must include a nonempty access_tokenresult limit must be greater than 0Signed out. Saved credentials were deleted.\n",0x38);
              if (!v71) goto label_100024db8;
label_100024db0:
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v79,v71,1);
              goto label_100024db8;
            }
            *(unsigned long *)&v8[8] = v53;
            *(unsigned long *)v8 = (unsigned long)v49;
            *(unsigned long *)&v44[8] = (unsigned long)v198;
            *(unsigned long *)v44 = v59;
            *(unsigned long *)v13 = v199;
            v49 = (long *******)0x8000000000000000;
            v85 = (void *)v71;
          }
          else {
            v71 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,(char *)0x10067d73b,0x3b);
            v49 = (long *******)0xffffffffffffffff;
          }
          goto label_100024dbc;
        }
label_100023b4c:
        if (*(int *)v49 == 0x61657263 && ((short *)v49)[2] == 0x6574) {
          if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v33,1,0)) {
            v63 = v197;
            goto label_100023b84;
          }
          __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCs82bWklYMk3w_3std4path7PathBufECs40CL2fjZNU_5delta(&v32,&v33,(char *)0x10067d7c5,10);
          __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v40,(char *)0x10067d7c5,10,&v32);
          v71 = (long *******)CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
          if (v71 != (long *******)0xffffffffffffffff) {
            v49 = v198;
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v32,&v33,"revisioninvalid_identityinvalid_timelineinvalid_revisiondirectory_in_useprotocol_versionowner_process_idsyncOpenwaitjsonstubListNodeRootseed",8);
            __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(v44,"revisioninvalid_identityinvalid_timelineinvalid_revisiondirectory_in_useprotocol_versionowner_process_idsyncOpenwaitjsonstubListNodeRootseed",8,&v32);
            *(unsigned long *)&v8[8] = v199;
            *(unsigned long *)v8 = (unsigned long)v49;
            v49 = (long *******)0x8000000000000002;
            v85 = (void *)v71;
            goto label_100024dbc;
          }
          v69 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,(char *)0x10067d7cf,0x3c);
          v85 = (void *)v69;
label_100024db8:
          v49 = (long *******)0xffffffffffffffff;
          v71 = v69;
          goto label_100024dbc;
        }
label_100023c44:
        v32 = (long ******)&v28;
        v43 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v34,0x10072c4f5,&v32);
        v71 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(2,&v34);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v33);
        if (!v28) goto label_100023cb4;
        v49 = v196;
        v52 = v28;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v52,1); // crossjump-dupe
label_100023cb4:
        v41 = (void *)v71;
        *(unsigned long *)v26 = 0xffffffffffffffff;
        v63 = 0xffffffffffffffff;
        goto label_100022bfc;
      }
label_100022844:
      if (v59 == 4) {
        if (*(int *)v181 == 0x68747561) {
          if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v30,1,0)) {
            v59 = v182;
            goto label_1000228ac;
          }
          __RNvMs_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB4_10ArgMatches17remove_subcommand(v25,&v30);
          if (*(unsigned long *)v25 == -1) goto label_1000237bc;
          v40._2_6_ = SUB166(*(unsigned __int128 *)v25,2);
          ((unsigned char *)&v40)[1] = SUB161(*(unsigned __int128 *)v25,1);
          *(char *)&v40 = SUB161(*(unsigned __int128 *)v25,0);
          v198 = (long *******)*(unsigned long *)&v25[8];
          v199 = CONCAT71(v139,v39);
          v85 = (long *******)CONCAT71(v141,v140);
          v8[8] = v143;
          *(unsigned long *)v8 = v142;
          memcpy(&v8[9],&v144,7);
          v31 = (long *******)v35;
          *(unsigned long *)v13 = v149;
          v59 = v199;
          if (v199 != 6) { // branch-flip
label_1000234bc:
            if (v59 != 5) {
label_100023500:
              if (v59 == 4) {
                if (*(int *)v198 != 0x74696177) goto label_100023de0;
                if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0)) {
                  v59 = v199;
                  goto label_100023538;
                }
                __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v33,&v31,"login_idactivateAuthWaitproducermessagesrevisioninvalid_identityinvalid_timelineinvalid_revisiondirectory_in_useprotocol_versionowner_process_idsyncOpenwaitjsonstubListNodeRootseed",8);
                __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v34,"login_idactivateAuthWaitproducermessagesrevisioninvalid_identityinvalid_timelineinvalid_revisiondirectory_in_useprotocol_versionowner_process_idsyncOpenwaitjsonstubListNodeRootseed",8,&v33);
                if (v34 == (long *******)0xffffffffffffffff) goto label_1000243ec;
                v57 = 2;
label_1000243e4:
                v45 = 0;
                v48 = v200;
                v71 = v34;
                v78 = (long *****)v38;
                goto label_1000247b8;
              }
label_100023538:
              if (v59 == 6) {
                v71 = v198;
                goto label_100023544;
              }
label_100023de0:
              v33 = (long *******)&v40;
              v201 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
              __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v32,0x10072c4f5,&v33);
              v71 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(2,&v32);
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v31);
              v52 = (long ******)CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
              if (v52) {
                v49 = v198;
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v52,1);
              }
              goto label_100023e30;
            }
            if (*(int *)v198 != 0x69676f6c || ((char *)v198)[4] != 'n') goto label_100023de0;
            if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0)) {
              v59 = v199;
              goto label_100023500;
            }
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(&v33,&v31,0x10067ead0,0x10);
            v46 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtCs40CL2fjZNU_5delta15RevertNoticeArgEEB1Q_(0x10067ead0,0x10,&v33);
            if ((v46 & 0xff) == 2) {
              v54 = (char *)0x10067dbf1;
              v47 = 0x42;
label_1000247a4:
              v71 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,v54,v47);
              v57 = 0xff;
              v45 = 1;
              goto label_1000247b8;
            }
            v77 = (unsigned long)v46 & 0xffffffff000000ff;
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(&v33,&v31,(char *)0x10067dc33,10);
            v46 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtCs40CL2fjZNU_5delta15RevertNoticeArgEEB1Q_((char *)0x10067dc33,10,&v33);
            if ((v46 & 0xff) == 2) {
              v54 = (char *)0x10067dc3d;
              v47 = 0x3c;
              goto label_1000247a4;
            }
            v76 = (char)v46;
            v71 = (long *******)0x10067dc79;
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(&v33,&v31,(char *)0x10067dc79,7);
            v46 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtCs40CL2fjZNU_5delta15RevertNoticeArgEEB1Q_((char *)0x10067dc79,7,&v33);
            if ((v46 & 0xff) == 2) {
              v54 = (char *)0x10067dc80;
              v47 = 0x39;
              goto label_1000247a4;
            }
            v75 = (char)v46;
            v45 = 0;
            v57 = 1;
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v31);
            v59 = CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
            v70 = v75;
            v16 = 1;
          }
          else {
            v71 = (long *******)*(unsigned long *)&v25[8]; // branch-flip
            if (*(int *)*(unsigned long *)&v25[8] != 0x74617473 || *(short *)(*(unsigned long *)&v25[8] + 4) != 0x7375) {
label_100023544:
              if (*(int *)v71 == 0x636e6163 && ((short *)v71)[2] == 0x6c65) {
                if (!(__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0) & 1)) {
                  __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v33,&v31,"login_idactivateAuthWaitproducermessagesrevisioninvalid_identityinvalid_timelineinvalid_revisiondirectory_in_useprotocol_versionowner_process_idsyncOpenwaitjsonstubListNodeRootseed",8);
                  __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v34,"login_idactivateAuthWaitproducermessagesrevisioninvalid_identityinvalid_timelineinvalid_revisiondirectory_in_useprotocol_versionowner_process_idsyncOpenwaitjsonstubListNodeRootseed",8,&v33);
                  if (v34 == (long *******)0xffffffffffffffff) {
label_1000243ec:
                    v54 = (char *)0x10067dcb9;
                    v47 = 0x3a;
                    goto label_1000247a4;
                  }
                  v57 = 3;
                  goto label_1000243e4;
                }
                if (v199 != 6) goto label_100023de0;
                v71 = v198;
              }
              if ((*(int *)v71 != 0x6f676f6c || ((short *)v71)[2] != 0x7475) || (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0) & 1)) goto label_100023de0;
              v57 = 4;
            }
            else {
              if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0)) {
                v59 = v199;
                goto label_1000234bc;
              }
              v57 = 0;
            }
            v45 = 0;
            v71 = v49;
label_1000247b8:
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v31);
            v59 = CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
            v16 = v57;
          }
          if (v59) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v198,v59,1);
            v75 = v70;
            v57 = v16;
          }
          memcpy(&v5,&v26,0x10);
          if (v45) goto label_100023e30;
          v63 = 0x8000000000000017;
          *(char *)&v41 = v57;
          *(unsigned long *)v26 = 0x8000000000000017;
          ((char *)&v41)[1] = (char)v77;
          ((char *)&v41)[2] = v76;
          ((unsigned int *)&v41)[1] = SUB164(*(unsigned __int128 *)v5,0xc);
          ((char *)&v41)[3] = v75;
          v102 = (undefined7)((unsigned long)v71 >> 8);
          v101 = (char)v71;
          v104 = (undefined7)((unsigned long)v78 >> 8);
          v103 = (char)v78;
          v108 = (unsigned short)((unsigned long)v48 >> 0x30);
          v107 = (unsigned int)((unsigned long)v48 >> 0x10);
          v106 = (char)((unsigned long)v48 >> 8);
          v105 = (char)v48;
          goto label_100022bfc;
        }
        if (*(int *)v181 != 0x6e65706f) goto label_100022bc0;
label_100022878:
        if (!__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v30,1,0)) {
          __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringECs40CL2fjZNU_5delta(v25,&v30,s_10067c620,6);
          __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v41,s_10067c620,6,v25);
          *(unsigned long *)v26 = 0x800000000000001d;
          v63 = 0x800000000000001d;
          goto label_100022bfc;
        }
        v59 = v182;
label_100022b84:
        if (v59 != 3) goto label_100022bc0;
        v49 = v181;
label_100022b90:
        if ((*(short *)v49 != 0x6c63 || ((char *)v49)[2] != 'i') || (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v30,1,0) & 1)) {
label_100022bc0:
          *(unsigned long *)&v25[8] = (unsigned long)__RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          *(unsigned long *)v25 = (unsigned long)&v36;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v37,0x10072c4f5,v25);
          v41 = (void *)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(2,v37);
          *(unsigned long *)v26 = 0xffffffffffffffff;
          v63 = 0xffffffffffffffff;
          goto label_100022bfc;
        }
        __RNvMs_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB4_10ArgMatches17remove_subcommand(v25,&v30);
        if (*(unsigned long *)v25 != -1) { // branch-flip
          v40._2_6_ = SUB166(*(unsigned __int128 *)v25,2);
          ((unsigned char *)&v40)[1] = SUB161(*(unsigned __int128 *)v25,1);
          *(char *)&v40 = SUB161(*(unsigned __int128 *)v25,0);
          v198 = (long *******)*(unsigned long *)&v25[8];
          v199 = CONCAT71(v139,v39);
          v85 = (long *******)CONCAT71(v141,v140);
          v8[8] = v143;
          *(unsigned long *)v8 = v142;
          memcpy(&v8[9],&v144,7);
          v31 = (long *******)v35;
          *(unsigned long *)v13 = v149;
          if (v199 != 4) { // branch-flip
label_100023858:
            if (((v199 == 3) && (*(short *)v198 == 0x726f && ((char *)v198)[2] == 'g')) && (!(__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0) & 1))) {
              __RNvXsl_Cs40CL2fjZNU_5deltaNtB5_10OrgCommandNtNtCs8oSmXJFo3OY_12clap_builder6derive14FromArgMatches20from_arg_matches_mut(&v33,&v31);
              v71 = (long *******)v201;
              if (v33 != (long *******)0xffffffffffffffff) { // branch-flip
                memcpy(&v14[1],&v203,7);
                v14[0] = v202;
                v14[8] = v42;
                memcpy(&v14[9],&v204,7);
                v192 = CONCAT71(v206,v205);
                v193 = CONCAT71(v208,v207);
                v49 = v33;
              }
              else {
                v49 = (long *******)0xfffffffffffffffe;
              }
label_100024a7c:
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v31);
              v59 = CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
              if (v59)
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v198,v59,1);
              if (v49 != (long *******)0xfffffffffffffffe) {
                v108 = SUB162(*(unsigned __int128 *)v14,0xe);
                v107 = SUB164(*(unsigned __int128 *)v14,10);
                v106 = SUB161(*(unsigned __int128 *)v14,9);
                v105 = SUB161(*(unsigned __int128 *)v14,8);
                v104 = SUB167(*(unsigned __int128 *)v14,1);
                v103 = SUB161(*(unsigned __int128 *)v14,0);
                v110 = (undefined7)((unsigned long)v192 >> 8);
                v109 = v192;
                v112 = (undefined7)((unsigned long)v193 >> 8);
                v111 = v193;
                *(unsigned long *)v26 = 0x800000000000001e;
                goto label_100024e0c;
              }
              goto label_100023cb4;
            }
          }
          else if (*(int *)*(unsigned long *)&v25[8] == 0x6e65706f) {
            if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0)) goto label_100023858;
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtNtCs82bWklYMk3w_3std3ffi6os_str8OsStringECs40CL2fjZNU_5delta(&v33,&v31,s_10067c620,6);
            __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v43,s_10067c620,6,&v33);
            v49 = (long *******)0xffffffffffffffff;
            v71 = (long *******)v43;
            goto label_100024a7c;
          }
          v33 = (long *******)&v40;
          v201 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v34,0x10072c4f5,&v33);
          v71 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(2,&v34);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v31);
          v52 = (long ******)CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
          if (v52) {
            v49 = v198;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v52,1);
          }
        }
        else {
label_100023c9c:
          v71 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(10,(char *)0x10067c911,0x31);
        }
        goto label_100023cb4;
      }
label_1000228ac:
      if (v59 == 3) {
        if (*(short *)v181 == 0x726f && ((char *)v181)[2] == 'g') {
          if (!(__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v30,1,0) & 1)) {
            __RNvXsl_Cs40CL2fjZNU_5deltaNtB5_10OrgCommandNtNtCs8oSmXJFo3OY_12clap_builder6derive14FromArgMatches20from_arg_matches_mut(v25,&v30);
            if (*(unsigned long *)v25 != -1) { // branch-flip
              v108 = (unsigned short)((unsigned long)v35 >> 0x30);
              v107 = (unsigned int)((unsigned long)v35 >> 0x10);
              v106 = (char)((unsigned long)v35 >> 8);
              v105 = (char)v35;
              v104 = v139;
              v103 = v39;
              v110 = v141;
              v109 = v140;
              v112 = (undefined7)((unsigned long)v142 >> 8);
              v111 = v142;
              v63 = 0x8000000000000018;
              v41 = (void *)*(unsigned long *)v25;
              v102 = SUB167(*(unsigned __int128 *)v25,9);
              v101 = SUB161(*(unsigned __int128 *)v25,8);
            }
            else {
              v63 = 0xffffffffffffffff;
              v41 = (void *)*(unsigned long *)&v25[8];
            }
            goto label_100022bfc;
          }
          v59 = v182;
          if (v182 != 3) goto label_100022adc;
        }
        v49 = v181;
        if (*(short *)v181 == 0x636d && ((char *)v181)[2] == 'p') {
          if (!__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v30,1,0)) {
            __RNvMs_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB4_10ArgMatches17remove_subcommand(v25,&v30);
            if ((long ******)*(unsigned long *)v25 == (long ******)0xffffffffffffffff) goto label_1000237bc;
            v28 = (long ******)*(unsigned long *)v25;
            v196 = (long *******)*(unsigned long *)&v25[8];
            v85 = (long *******)CONCAT71(v141,v140);
            v8[8] = v143;
            *(unsigned long *)v8 = v142;
            memcpy(&v8[9],&v144,7);
            v31 = (long *******)v35;
            *(unsigned long *)v13 = v149;
            if ((CONCAT71(v139,v39) == 6) && (*(int *)*(unsigned long *)&v25[8] == 0x72616573 && *(short *)(*(unsigned long *)&v25[8] + 4) == 0x6863)) {
              if (!(__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0) & 1)) goto label_1000242d0;
            }
            v32 = (long ******)&v28;
            v43 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v34,0x10072c4f5,&v32);
            v71 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(2,&v34);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v31);
            if (v28) {
              v49 = v196;
              v52 = v28;
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v52,1);
            }
            goto label_100023e30;
          }
          v59 = v182;
          goto label_100022adc;
        }
        goto label_100022b90;
      }
label_100022adc:
      if (v59 != 2) {
label_100022b10:
        if (v59 == 6) {
          v58 = v181;
          goto label_1000227f0;
        }
        goto label_100022b20;
      }
      if (*(short *)v181 != 0x6264) goto label_100022bc0;
      if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v30,1,0)) {
        v59 = v182;
        goto label_100022b10;
      }
      v49 = (long *******)0x10067eba0;
      __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtNtCs82bWklYMk3w_3std4path7PathBufECs40CL2fjZNU_5delta(v25,&v30,"databaseDATABASEcode\r",8);
      __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v40,"databaseDATABASEcode\r",8,v25);
      __RNvMs_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB4_10ArgMatches17remove_subcommand(v25,&v30);
      v80 = v55;
      if ((long *******)*(unsigned long *)v25 == (long *******)0xffffffffffffffff) goto label_100023d14;
      v34 = (long *******)*(unsigned long *)v25;
      v38 = (void *)*(unsigned long *)&v25[8];
      v200 = (unsigned long *)CONCAT71(v139,v39);
      v85 = (long *******)CONCAT71(v141,v140);
      v8[8] = v143;
      *(unsigned long *)v8 = v142;
      memcpy(&v8[9],&v144,7);
      v31 = (long *******)v35;
      *(unsigned long *)v13 = v149;
      v48 = v200;
      if (v200 != (unsigned long *)0x5) {
label_1000240a4:
        if (v48 != (unsigned long *)0x9) {
label_1000240f0:
          if (v48 != (unsigned long *)0xe) { // branch-flip
label_100024148:
            if (v48 != (unsigned long *)0x4) goto label_1000246dc;
            if (*(int *)v38 != 0x65646f6e) {
              v2 = *(int *)v38;
label_1000246d8:
              if ((v2 != 0x746f6f72) || (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0) & 1)) goto label_1000246dc;
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneNtCsghpBqRFaYSg_4uuid4UuidECs40CL2fjZNU_5delta(&v33,&v31,(char *)0x10067d4ba,2);
              __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtCsghpBqRFaYSg_4uuid4UuidEECs40CL2fjZNU_5delta(&v28,(char *)0x10067d4ba,2,&v33);
              v49 = v196;
              if ((char)v28 == '\x01') {
                v78 = (long *****)((unsigned long)v28 >> 8 & 0xff);
                v194 = *(unsigned int *)((char *)&v28 + 2);
                v195 = ((unsigned short *)&v28)[3];
                v77 = v197 & 0xff;
                v62 = '\x05';
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v31);
                goto label_100024548;
              }
label_100024b68:
              v54 = (char *)0x10067d4bc;
              v47 = 0x34;
              goto label_100024b8c;
            }
            if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0) & 1) {
              if (v200 != (unsigned long *)0x4) goto label_1000246dc;
              v2 = *(int *)v38;
              goto label_1000246d8;
            }
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_oneyECs40CL2fjZNU_5delta(&v33,&v31,(char *)0x10067d4ba,2);
            *(unsigned __int128 *)v5 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionjEECs40CL2fjZNU_5delta((char *)0x10067d4ba,2,&v33);
            v49 = SUB168(*(unsigned __int128 *)v5,8);
            if (SUB168(*(unsigned __int128 *)v5,0) != 1) goto label_100024b68;
            v45 = 0;
            v62 = '\x04';
          }
          else {
            if (*(long *****)v38 != (long ****)0x656572746b726f77 || *(long *)((long)v38 + 6) != 0x73656c69662d6565) goto label_1000246dc;
            if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0)) {
              v48 = v200;
              goto label_100024148;
            }
            __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onejECs40CL2fjZNU_5delta(&v33,&v31,"topthe following required argument was not provided: topdigeststhe following required argument was not provided: digestsList local account stores and the current account markerPrint streaming size statistics as JSONAttribute nodes to roots and report shared or unreachable bytesWorktreeFilesTOPDIGESTSReport the largest worktree file paths by stored content bytesDecode one node\'s blob to JSON using the registered schemasDecode one root\'s blob to JSON using the registered schemasthe following required argument was not provided: external_idProducerArgsdescription() is deprecated; use Display",3);
            *(unsigned __int128 *)v5 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionjEECs40CL2fjZNU_5delta("topthe following required argument was not provided: topdigeststhe following required argument was not provided: digestsList local account stores and the current account markerPrint streaming size statistics as JSONAttribute nodes to roots and report shared or unreachable bytesWorktreeFilesTOPDIGESTSReport the largest worktree file paths by stored content bytesDecode one node\'s blob to JSON using the registered schemasDecode one root\'s blob to JSON using the registered schemasthe following required argument was not provided: external_idProducerArgsdescription() is deprecated; use Display",3,&v33);
            v49 = SUB168(*(unsigned __int128 *)v5,8);
            if (SUB168(*(unsigned __int128 *)v5,0) != 1) { // branch-flip
              v54 = "the following required argument was not provided: topdigeststhe following required argument was not provided: digestsList local account stores and the current account markerPrint streaming size statistics as JSONAttribute nodes to roots and report shared or unreachable bytesWorktreeFilesTOPDIGESTSReport the largest worktree file paths by stored content bytesDecode one node\'s blob to JSON using the registered schemasDecode one root\'s blob to JSON using the registered schemasthe following required argument was not provided: external_idProducerArgsdescription() is deprecated; use Display";
              v47 = 0x35;
            }
            else {
              __RINvMs0_NtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB6_10ArgMatches14try_remove_onebECs40CL2fjZNU_5delta(&v33,&v31,"digeststhe following required argument was not provided: digestsList local account stores and the current account markerPrint streaming size statistics as JSONAttribute nodes to roots and report shared or unreachable bytesWorktreeFilesTOPDIGESTSReport the largest worktree file paths by stored content bytesDecode one node\'s blob to JSON using the registered schemasDecode one root\'s blob to JSON using the registered schemasthe following required argument was not provided: external_idProducerArgsdescription() is deprecated; use Display",7);
              v46 = __RINvMNtNtCs8oSmXJFo3OY_12clap_builder6parser5errorNtB3_12MatchesError6unwrapINtNtCs8Mbv00yxnRz_4core6option6OptionNtCs40CL2fjZNU_5delta15RevertNoticeArgEEB1Q_("digeststhe following required argument was not provided: digestsList local account stores and the current account markerPrint streaming size statistics as JSONAttribute nodes to roots and report shared or unreachable bytesWorktreeFilesTOPDIGESTSReport the largest worktree file paths by stored content bytesDecode one node\'s blob to JSON using the registered schemasDecode one root\'s blob to JSON using the registered schemasthe following required argument was not provided: external_idProducerArgsdescription() is deprecated; use Display",7,&v33);
              v78 = (long *****)((unsigned long)v46 & 0xffffffff000000ff);
              if ((v46 & 0xff) != 2) {
                v45 = 0;
                v62 = '\x03';
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v31);
                v18 = 0;
                goto label_100024548;
              }
              v54 = "the following required argument was not provided: digestsList local account stores and the current account markerPrint streaming size statistics as JSONAttribute nodes to roots and report shared or unreachable bytesWorktreeFilesTOPDIGESTSReport the largest worktree file paths by stored content bytesDecode one node\'s blob to JSON using the registered schemasDecode one root\'s blob to JSON using the registered schemasthe following required argument was not provided: external_idProducerArgsdescription() is deprecated; use Display";
              v47 = 0x39;
            }
label_100024b8c:
            v49 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(9,v54,v47);
            v62 = '\xff';
            v45 = 1;
          }
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v31);
          v18 = v45;
          goto label_100024548;
        }
        if (*(long *****)v38 == (long ****)0x7475626972747461 && ((char *)v38)[8] == 'e') {
          if (!__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0)) {
            v62 = '\x02';
            goto label_10002453c;
          }
          v48 = v200;
          goto label_1000240f0;
        }
label_1000246dc:
        v33 = (long *******)&v34;
        v201 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v32,0x10072c4f5,&v33);
        v71 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(2,&v32);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v31);
        if (v34)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v34,1);
        goto label_10002472c;
      }
      v49 = (long *******)0x73;
      v60 = (long *****)*(unsigned long *)&v25[8];
      if (*(int *)*(unsigned long *)&v25[8] != 0x72657375 || *(char *)(*(unsigned long *)&v25[8] + 4) != 's') { // branch-flip
label_100023984:
        if (*(int *)v60 != 0x74617473 || ((char *)v60)[4] != 's') goto label_1000246dc;
        if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0)) {
          v48 = v200;
          goto label_1000240a4;
        }
        v45 = 0;
        v62 = '\x01';
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v31);
        v18 = 0;
      }
      else {
        if (__RNvMNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matchesNtB2_10ArgMatches11contains_id(&v31,1,0) & 1) {
          v48 = v200;
          if (v200 != (unsigned long *)0x5) goto label_1000240a4;
          v60 = (long *****)v38;
          goto label_100023984;
        }
        v62 = '\0';
label_10002453c:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v31);
label_100024548:
        v45 = 0;
        v18 = 0;
      }
label_100024548:
      if (v34) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v38,v34,1);
        v45 = v18;
      }
      v71 = v49;
      if (v45) goto label_10002472c;
      v190 = v194;
      v191 = v195;
      v41 = (long)CONCAT62(SUB86(v40,2),CONCAT11(((unsigned char *)&v40)[1],(char)v40));
      v71 = v198;
      if (v41 != (void *)0xfffffffffffffffe) {
        v107 = v194;
        v108 = v195;
        v63 = 0x800000000000001a;
        *(unsigned long *)v26 = 0x800000000000001a;
        v102 = (undefined7)((unsigned long)v198 >> 8);
        v101 = (char)v198;
        v104 = (undefined7)((unsigned long)v199 >> 8);
        v103 = v199;
        v110 = (undefined7)((unsigned long)v49 >> 8);
        v109 = (char)v49;
        v112 = (undefined7)(v77 >> 8);
        v111 = v77;
        v105 = v62;
        v106 = (char)v78;
        goto label_100022bfc;
      }
      goto label_10002474c;
    }
    v63 = 0xffffffffffffffff;
    v58 = v71;
  }
label_100022c50:
  if (v66 == (long ******)0xfffffffffffffffe) {
    v66 = (long ******)0xfffffffffffffffe;
    v51 = v84;
    while( true ) {
      v47 = __RINvNtCs8oSmXJFo3OY_12clap_builder6derive12format_errorNtCs40CL2fjZNU_5delta7OptionsEBT_(v51);
      *(unsigned long *)v26 = (char[8])v47;
      __RNvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB2_5Error4exitCs40CL2fjZNU_5delta(v26);
label_100024fc8:
      v54 = (char *)0x10067c911;
      v47 = 10;
      v56 = 0x31;
      while( true ) {
        v51 = (long *******)__RINvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB3_5Error3rawReECs40CL2fjZNU_5delta(v47,v54,v56);
label_100024fe0:
        if (&v67[-1] <= (char *)0xfffffffffffffffd)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v83,v67,1);
label_100024f64:
        if ((v66 == (long ******)0xffffffffffffffff) || (!v66)) break;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v66,1);
        v47 = __RINvNtCs8oSmXJFo3OY_12clap_builder6derive12format_errorNtCs40CL2fjZNU_5delta7OptionsEBT_(v51);
        *(unsigned long *)v26 = (char[8])v47;
        __RNvMNtCs8oSmXJFo3OY_12clap_builder5errorNtB2_5Error4exitCs40CL2fjZNU_5delta(v26);
label_100024f94:
        v54 = (char *)0x10067c78a;
        v47 = 9;
        v56 = 0x3b;
      }
    }
  }
  v91 = v148;
  v92 = v149;
  v93 = v150;
  v94 = v151;
  v95 = v152;
  v96 = v153;
  v89 = CONCAT71(v139,v39);
  v87 = (long *******)*(unsigned long *)v25;
  v88 = (long *******)*(unsigned long *)&v25[8];
  v90 = (long *******)v35;
  memcpy(&v7[1],&v141,7);
  v7[0] = v140;
  *(unsigned long *)&v7[8] = v142;
  memcpy(&v9[1],&v144,7);
  v9[0] = v143;
  *(unsigned short *)&v9[8] = v145;
  v9[10] = v146;
  memcpy(&v9[0xb],&v147,5);
  v85 = (void *)v84;
  *(unsigned long *)&v8[8] = (unsigned long)v67;
  *(unsigned long *)v8 = v82;
  *(unsigned long *)&v44[8] = v81;
  *(unsigned long *)v44 = (unsigned long)v83;
  v13[1] = v74;
  v13[0] = v55;
  v13[2] = v72;
  v13[3] = v68;
  *(unsigned long *)&v13[8] = v63;
  v97 = v154;
  v31 = (long *******)v66;
  v86 = v58;
  v99 = v73;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtNtNtCs8oSmXJFo3OY_12clap_builder6parser7matches11arg_matches10ArgMatchesECs40CL2fjZNU_5delta(&v27);
  if (v63 != 0xffffffffffffffff) { // branch-flip
    v61 = v63 + 0x7fffffffffffffea;
    if (v63 <= 0x8000000000000015)
      v61 = 5;
    if (4 <= (long)v61) { // branch-flip
      if ((long)v61 <= 5) {
        if (v61 != 4) { // branch-flip
          v61 = v63 ^ 0x8000000000000000;
          if (0 <= (long)v63)
            v61 = 0x14;
          if (7 <= (long)v61) { // branch-flip
            if (v61 - 7 <= 1) goto label_100023360;
            if (v61 == 9) goto label_100022e5c;
            if ((v61 != 0xf) || (v89 == -1)) goto label_1000231c4;
          }
          else if (3 <= v61) {
            if (v61 - 3 <= 1) {
              v65 = (long *******)0x2;
              v34 = (long *******)0x2;
              v52 = (long ******)__RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize();
              v51 = (long *******)v29;
              goto label_10002336c;
            }
            goto label_1000231c4;
          }
          v65 = (long *******)0x3;
          v34 = (long *******)0x3;
          v52 = (long ******)__RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize();
          v51 = (long *******)v29;
        }
        else {
          if (!(char)v89) {
            v38 = (void *)0x10067b342;
label_1000232f8:
            v200 = (unsigned long *)0xe;
            goto label_100022dd0;
          }
label_1000231c4:
          v65 = (long *******)0x4;
          v34 = (long *******)0x4;
          v52 = (long ******)__RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize();
          v51 = (long *******)v29;
        }
        goto label_10002336c;
      }
      if (v61 != 6) { // branch-flip
        if (v61 == 7) {
          v38 = (void *)0x10067b350;
          v200 = (unsigned long *)0xa;
          goto label_100022dd0;
        }
        if (v58 == (long *******)0xffffffffffffffff) {
          v38 = (void *)0x10067b35a;
          goto label_1000232f8;
        }
      }
      else if (v58 == (long *******)0x8000000000000000) {
label_100023360:
        v65 = (long *******)0x1;
        v34 = (long *******)0x1;
        v52 = (long ******)__RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize();
        v51 = (long *******)v29;
        goto label_10002336c;
      }
    }
    else if (3 <= v61) goto label_1000231c4;
label_100022e5c:
    v65 = NULL;
    v34 = NULL;
    v52 = (long ******)__RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize();
    v51 = (long *******)v29;
  }
  else {
    v38 = (void *)0x10067b368;
    v200 = (unsigned long *)0x5;
label_100022dd0:
    if (v73 & 1) {
      v34 = (long *******)0x5;
      v29 = (long ******)&v38;
      *(long ********)v26 = (long *******)&v29;
      v41 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v39,0x10072bffe,v26);
      v144 = 0;
      v143 = '\x10';
      v145 = 0xf00;
      v142 = 0x10067ea10;
      *(unsigned long *)&v15[8] = 0;
      *(unsigned long *)v15 = *(unsigned long *)&v25[8];
      *(unsigned __int128 *)v25 = *(unsigned __int128 *)v15 << 0x40;
      v29 = (char *)__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtCs40CL2fjZNU_5delta14CommandFailureE4fromB1l_(v25);
      v47 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout();
      *(unsigned long *)v25 = v47;
      *(unsigned long *)v26 = (char[8])__RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(v25);
      v55 = 1;
      v65 = v34;
      goto label_1000233d4;
    }
    v34 = (long *******)0x5;
    v65 = (long *******)0x5;
    v73 = 0;
    v52 = (long ******)__RNvNtCsf6Ugp14WWaS_9delta_app13tenant_config10initialize();
    v51 = (long *******)v29;
  }
label_10002336c:
  v29 = (char *)v52;
  if ((long ******)v29) {
    v47 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout();
    *(unsigned long *)v25 = v47;
    v47 = __RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(v25);
    *(unsigned long *)v26 = (char[8])v47;
    v55 = v73 & 1;
label_1000233d4:
    v63 = __RINvCs40CL2fjZNU_5delta14report_failureNtNtNtCs82bWklYMk3w_3std2io5stdio10StdoutLockEB2_(&v29,v65,v55,v26);
    v2 = *(int *)((long)*(unsigned long *)v26 + 0x10);
    *(int *)((long)*(unsigned long *)v26 + 0x10) = v2 + -1;
    if (!(v2 + -1)) {
      *(unsigned long *)((long)*(unsigned long *)v26 + 8) = 0;
      __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*(unsigned long *)*(unsigned long *)v26);
    }
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v29);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta7OptionsEBD_(&v31);
    return v63;
  }
  v29 = (char *)v51; // branch-flip
  if (v55 & 1) {
    v47 = 0;
    __RNvCs40CL2fjZNU_5delta22current_cli_executable(v25);
    v59 = *(unsigned long *)v25;
    v51 = (long *******)*(unsigned long *)&v25[8];
label_100022eb0:
    if (v59 != -1) { // branch-flip
      v49 = (long *******)CONCAT71(v139,v39);
      v45 = (v55 & 1) == 0;
      v27 = 0x10067b833;
      if (v45)
        v27 = 0x10067b83c;
      v133 = 9;
      if (v45)
        v133 = 0xb;
      *(unsigned long *)&v25[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      *(unsigned long *)v25 = (unsigned long)&v27;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v30,0x10072c1bd,v25);
      v22 = v184;
      v56 = v183;
      v33 = NULL;
      v201 = (void *)0x8;
      v203 = 0;
      v202 = '\0';
      *(unsigned __int128 *)v5 = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(v51,v49);
      if (SUB168(*(unsigned __int128 *)v5,0)) {
        *(unsigned __int128 *)v5 = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(SUB168(*(unsigned __int128 *)v5,0),SUB168(*(unsigned __int128 *)v5,8));
        if (SUB168(*(unsigned __int128 *)v5,0)) {
          *(unsigned __int128 *)v5 = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(SUB168(*(unsigned __int128 *)v5,0),SUB168(*(unsigned __int128 *)v5,8));
          if (SUB168(*(unsigned __int128 *)v5,0)) {
            *(unsigned __int128 *)v5 = __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(SUB168(*(unsigned __int128 *)v5,0),SUB168(*(unsigned __int128 *)v5,8));
            v53 = SUB168(*(unsigned __int128 *)v5,0);
            if (v53) {
              __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path6parent(v53,SUB168(*(unsigned __int128 *)v5,8));
              __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v25,v53,SUB168(*(unsigned __int128 *)v5,8),v56,v22);
              v71 = (long *******)CONCAT71(v203,v202);
              if (v71 == v33)
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&v33);
              *(char (*)[16])((long)v201 + (long)v71 * 3 * 8) = *(unsigned __int128 *)v25;
              *(long *******)((char (*)[16])((long)v201 + (long)v71 * 3 * 8))[1] = (long ******)CONCAT71(v139,v39);
              v203 = (undefined7)((unsigned long)(char *)((long)v71 + 1) >> 8);
              v202 = (char)(char *)((long)v71 + 1);
            }
          }
        }
      }
      __RNvCs1aoB3gXmycE_4dirs8home_dir(&v29);
      v71 = (long *******)v29;
      if ((long *******)v29 != (long *******)0xffffffffffffffff) {
        v58 = (long *******)v165;
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v25,v165,CONCAT71(v167,v166),0x10067b847,0xc);
        v21 = *(unsigned long *)&v25[8];
        __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v26,*(unsigned long *)&v25[8],CONCAT71(v139,v39),v56,v22);
        v69 = (long *******)CONCAT71(v203,v202);
        if (v69 == v33)
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&v33);
        *(char (*)[16])((long)v201 + (long)v69 * 3 * 8) = *(unsigned __int128 *)v26;
        *(long *******)((char (*)[16])((long)v201 + (long)v69 * 3 * 8))[1] = (long ******)CONCAT71(v102,v101);
        v203 = (undefined7)((unsigned long)(char *)((long)v69 + 1) >> 8);
        v202 = (char)(char *)((long)v69 + 1);
        if (*(unsigned long *)v25)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,*(unsigned long *)v25,1);
        if (v71)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v71,1);
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v48 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0xd,1);
      if (!v48) {
        v52 = (long ******)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0xd);
label_10002500c:
        *(unsigned long *)&v25[8] = (unsigned long)__RNvXs1g_NtCs8Mbv00yxnRz_4core3fmtRNtNtNtCs82bWklYMk3w_3std3ffi6os_str5OsStrNtB6_5Debug3fmtCs40CL2fjZNU_5delta;
        *(unsigned long *)v25 = (unsigned long)v26;
        v139 = (undefined7)((unsigned long)&v29 >> 8);
        v39 = (char)&v29;
        v35 = __RNvXs3_NtNtCs8Mbv00yxnRz_4core2io5errorNtB5_5ErrorNtNtB9_3fmt7Display3fmt;
        v29 = (char *)v52;
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10072c7e3,v25,0x100760020); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      *v48 = CONCAT35(dat_10067b858,dat_10067b853);
      *(unsigned long *)((long)v48 + 5) = CONCAT53(dat_10067b85b,dat_10067b858);
      __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path5__join(v25,v48,0xd,v56,v22);
      if (v30)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v56,v30,1);
      v71 = (long *******)CONCAT71(v203,v202);
      if (v71 == v33)
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs82bWklYMk3w_3std4path7PathBufE8grow_oneCsNn12BVW0uK_4util(&v33);
      *(char (*)[16])((long)v201 + (long)v71 * 3 * 8) = *(unsigned __int128 *)v25;
      *(long *******)((char (*)[16])((long)v201 + (long)v71 * 3 * 8))[1] = (long ******)CONCAT71(v139,v39);
      v203 = (undefined7)((unsigned long)(char *)((long)v71 + 1) >> 8);
      v202 = (char)(char *)((long)v71 + 1);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v48,0xd,1);
      *(unsigned long *)v26 = (char[8])v201;
      v41 = v201;
      v102 = (undefined7)((unsigned long)v33 >> 8);
      v101 = (char)v33;
      v104 = (undefined7)((unsigned long)(long *******)((long)v201 + CONCAT71(v203,v202) * 3 * 8) >> 8);
      v103 = (char)(long *******)((long)v201 + CONCAT71(v203,v202) * 3 * 8);
      __RINvXs4_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB6_8IntoIterNtNtCs82bWklYMk3w_3std4path7PathBufENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator8try_folduNCINvNvB1x_4find5checkBX_NCNvCs40CL2fjZNU_5delta16delegate_channel0E0INtNtNtB1F_3ops12control_flow11ControlFlowBX_EEB35_(v25,v26);
      v53 = *(unsigned long *)v25;
      if (*(unsigned long *)v25 != -1) { // branch-flip
        v50 = (char[8])*(unsigned long *)&v25[8];
        v71 = (long *******)CONCAT71(v139,v39);
        v63 = CONCAT71(v104,v103) - (long)v41;
        if (v63) {
          v63 /= 0x18;
          v69 = &((long *******)v41)[1];
          do {
            if (v69[-1])
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v69,v69[-1],1);
            v69 = &v69[3];
            v63 -= 1;
          } while (v63);
        }
        if (CONCAT71(v102,v101))
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)v26,CONCAT71(v102,v101) * 0x18,8);
        __RNvNtNtCs82bWklYMk3w_3std3sys2fs12canonicalize(v26,v50,v71);
        v69 = (long *******)v41;
        v19 = *(unsigned long *)v26;
        if (*(unsigned long *)v26 != 0xffffffffffffffff) { // branch-flip
          v47 = CONCAT71(v102,v101);
          __RNvNtNtCs82bWklYMk3w_3std3sys2fs12canonicalize(v26,v51,v49);
          v58 = (long *******)v41;
          v20 = *(unsigned long *)v26;
          if (*(unsigned long *)v26 != 0xffffffffffffffff) { // branch-flip
            v56 = CONCAT71(v102,v101);
            __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path10components(&v33,v69,v47);
            __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path10components(&v29,v58,v56);
            v24 = (long *******)v201;
            v17 = v33;
            v49 = (long *******)v165;
            if ((((v201 != v165) || ((char)v211 != v176)) || (((char *)&v211)[1] != '\x02')) || ((v177 != '\x02' || (memcmp(v33,v29,(unsigned long)v201))))) {
              if (v202 != '\xff') {
                v27 = CONCAT17(v42,v203);
                v133 = CONCAT17(v205,v204);
                v134 = CONCAT17(v207,v206);
                v135 = v208;
                v137 = v210;
                v136 = v209;
              }
              v103 = (unsigned long)v27 >> 0x38;
              v102 = (undefined7)v27;
              v105 = (unsigned long)v133 >> 0x38;
              v104 = (undefined7)v133;
              *(unsigned long *)v26 = (char[8])v17;
              v41 = (void *)v24;
              v101 = v202;
              v109 = (unsigned long)v134 >> 0x38;
              v108 = (unsigned short)((unsigned long)v134 >> 0x28);
              v107 = (unsigned int)((unsigned long)v134 >> 8);
              v106 = (char)v134;
              v110 = v135;
              v112 = v137;
              v111 = v136;
              v113 = v211;
              v114 = v212;
              if (v166 != '\xff') {
                v30 = CONCAT17(v168,v167);
                v183 = CONCAT17(v170,v169);
                v184 = CONCAT17(v172,v171);
                v185 = v173;
                v187 = v175;
                v186 = v174;
              }
              v145 = CONCAT11(v177,v176);
              *(unsigned long *)&v25[8] = (unsigned long)v49;
              *(unsigned long *)v25 = (unsigned long)v29;
              v39 = v166;
              *(unsigned long *)&v12[8] = v183;
              *(unsigned long *)v12 = v30;
              v140 = (unsigned long)v183 >> 0x38;
              v35 = SUB168(*(unsigned __int128 *)v12,7);
              v139 = (undefined7)v30;
              v142 = CONCAT71(v185,(char)((unsigned long)v184 >> 0x38));
              v141 = (undefined7)v184;
              v144 = v187;
              v143 = v186;
              v146 = v178;
              if (!(__RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3rev3RevNtNtCs82bWklYMk3w_3std4path10ComponentsENtNtNtBa_6traits8iterator8Iterator5eq_byB3_NCINvYB3_B1v_2eqB3_E0ECs40CL2fjZNU_5delta(v26,v25) & 1)) {
                if (v20)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v20,1);
                if (v19)
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v19,1);
                __RNvMs_NtNtNtNtCs82bWklYMk3w_3std3sys7process4unix6commonNtB4_7Command3new(v25,v50,v71);
                __RNvNtCs82bWklYMk3w_3std3env7args_os(v26);
                v108 = 0;
                v107 = 0;
                v106 = 0;
                v105 = '\x01';
                __RINvMsi_NtCs82bWklYMk3w_3std7processNtB6_7Command4argsINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters4skip4SkipNtNtB8_3env6ArgsOsENtNtNtB8_3ffi6os_str8OsStringECs40CL2fjZNU_5delta(v25,v26);
                v47 = __RNvXNtNtNtCs82bWklYMk3w_3std2os4unix7processNtNtB8_7process7CommandNtB2_10CommandExt4exec(v25);
                v33 = (long *******)v50;
                v29 = (long *******)&v33;
                v165 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
                v201 = (void *)v71;
                __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v26,0x10072c89e,&v29);
                v49 = (long *******)__RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v47,v26);
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs82bWklYMk3w_3std7process7CommandECs40CL2fjZNU_5delta(v25);
                goto label_100023fbc;
              }
            }
            if (v20)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v20,1);
            if (v19)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v19,1);
            v45 = (v55 & 1) == 0;
            *(long ********)v26 = (char[8])(long *******)0x10067b3e1;
            if (v45)
              *(long ********)v26 = (char[8])(long *******)0x10067b3e4;
            v41 = (void *)0x3;
            if (v45)
              v41 = (void *)0x5;
            *(unsigned long *)&v25[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
            *(unsigned long *)v25 = (unsigned long)v26;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v32,0x10072bf23,v25);
            v49 = (long *******)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(&v32);
          }
          else {
            v29 = (long *******)&v33;
            v165 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
            v33 = v51;
            v201 = (void *)v49;
            __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v25,0x10072c8af,&v29);
            v49 = (long *******)__RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v58,v25);
            if (v19)
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69,v19,1);
          }
        }
        else {
          v33 = (long *******)v50;
          v29 = (long *******)&v33;
          v165 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v201 = (void *)v71;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v25,0x10072c8af,&v29);
          v49 = (long *******)__RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v69,v25);
        }
label_100023fbc:
        if (v53) {
          v47 = 1;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v53,v47); // crossjump-dupe
        }
      }
      else {
        __RNCNvCs40CL2fjZNU_5delta16delegate_channels_0B3_(&v29,v47);
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v25);
        v49 = (long *******)__RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorNtNtCshxvaOLs88l5_5alloc6string6StringEECs40CL2fjZNU_5delta(&v29,v25);
        v63 = CONCAT71(v104,v103) - (long)v41;
        if (v63) {
          v63 /= 0x18;
          v71 = &((long *******)v41)[1];
          do {
            if (v71[-1])
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v71,v71[-1],1);
            v71 = &v71[3];
            v63 -= 1;
          } while (v63);
        }
        if (CONCAT71(v102,v101)) {
          v53 = CONCAT71(v102,v101) * 0x18;
          v47 = 8;
          v50 = *(unsigned long *)v26;
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v53,v47);
        }
      }
      if (v59)
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v51,v59,1);
      v132 = CONCAT62(v100,CONCAT11(v99,v98));
      v121 = *(unsigned long *)v7;
      v122 = (long *******)*(unsigned long *)&v7[8];
      v123 = *(unsigned long *)v9;
      v124 = (long *******)*(unsigned long *)&v9[8];
      v108 = SUB162(*(unsigned __int128 *)v44,6);
      v107 = SUB164(*(unsigned __int128 *)v44,2);
      v106 = SUB161(*(unsigned __int128 *)v44,1);
      v105 = SUB161(*(unsigned __int128 *)v44,0);
      v110 = SUB167(*(unsigned __int128 *)v44,9);
      v109 = SUB161(*(unsigned __int128 *)v44,8);
      v112 = SUB167(*(unsigned __int128 *)v13,1);
      v111 = SUB161(*(unsigned __int128 *)v13,0);
      v115 = SUB165(*(unsigned __int128 *)v13,0xb);
      v114 = SUB161(*(unsigned __int128 *)v13,10);
      v113 = SUB162(*(unsigned __int128 *)v13,8);
      v41 = v85;
      *(unsigned long *)v26 = (char[8])v31;
      v104 = SUB167(*(unsigned __int128 *)v8,9);
      v103 = SUB161(*(unsigned __int128 *)v8,8);
      v102 = SUB167(*(unsigned __int128 *)v8,1);
      v101 = SUB161(*(unsigned __int128 *)v8,0);
    }
    else {
      v132 = CONCAT62(v100,CONCAT11(v99,v98));
      v121 = *(unsigned long *)v7;
      v122 = (long *******)*(unsigned long *)&v7[8];
      v123 = *(unsigned long *)v9;
      v124 = (long *******)*(unsigned long *)&v9[8];
      v108 = SUB162(*(unsigned __int128 *)v44,6);
      v107 = SUB164(*(unsigned __int128 *)v44,2);
      v106 = SUB161(*(unsigned __int128 *)v44,1);
      v105 = SUB161(*(unsigned __int128 *)v44,0);
      v110 = SUB167(*(unsigned __int128 *)v44,9);
      v109 = SUB161(*(unsigned __int128 *)v44,8);
      v112 = SUB167(*(unsigned __int128 *)v13,1);
      v111 = SUB161(*(unsigned __int128 *)v13,0);
      v115 = SUB165(*(unsigned __int128 *)v13,0xb);
      v114 = SUB161(*(unsigned __int128 *)v13,10);
      v113 = SUB162(*(unsigned __int128 *)v13,8);
      v41 = v85;
      *(unsigned long *)v26 = (char[8])v31;
      v104 = SUB167(*(unsigned __int128 *)v8,9);
      v103 = SUB161(*(unsigned __int128 *)v8,8);
      v102 = SUB167(*(unsigned __int128 *)v8,1);
      v101 = SUB161(*(unsigned __int128 *)v8,0);
      v49 = v51;
      if (!v51) goto label_100023210;
    }
    *(char *)&v40 = '\x01';
    v116 = v86;
    v117 = v87;
    v118 = v88;
    v119 = v89;
    v120 = v90;
    v125 = v91;
    v126 = v92;
    v127 = v93;
    v128 = v94;
    v129 = v95;
    v130 = v96;
    v131 = v97;
    v198 = v49;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs40CL2fjZNU_5delta7OptionsEBD_(v26);
    v29 = (char *)v49;
  }
  else {
    if ((v74 | v72) & 1) {
      v41 = (void *)0x10;
      *(unsigned long *)v26 = 0x10067ea30;
      v52 = (long ******)__RNvNtNtNtCs82bWklYMk3w_3std3sys3env4unix8unsetenv(0x10067ea30,0x10);
      if (v52) goto label_10002500c;
    }
    if (v74 & 1) {
      v47 = 1;
      __RNvCs40CL2fjZNU_5delta22current_cli_executable(v25);
      v59 = *(unsigned long *)v25;
      v51 = (long *******)*(unsigned long *)&v25[8];
      goto label_100022eb0;
    }
    v132 = CONCAT62(v100,CONCAT11(v99,v98));
    v121 = *(unsigned long *)v7;
    v122 = (long *******)*(unsigned long *)&v7[8];
    v123 = *(unsigned long *)v9;
    v124 = (long *******)*(unsigned long *)&v9[8];
    v108 = SUB162(*(unsigned __int128 *)v44,6);
    v107 = SUB164(*(unsigned __int128 *)v44,2);
    v106 = SUB161(*(unsigned __int128 *)v44,1);
    v105 = SUB161(*(unsigned __int128 *)v44,0);
    v110 = SUB167(*(unsigned __int128 *)v44,9);
    v109 = SUB161(*(unsigned __int128 *)v44,8);
    v112 = SUB167(*(unsigned __int128 *)v13,1);
    v111 = SUB161(*(unsigned __int128 *)v13,0);
    v115 = SUB165(*(unsigned __int128 *)v13,0xb);
    v114 = SUB161(*(unsigned __int128 *)v13,10);
    v113 = SUB162(*(unsigned __int128 *)v13,8);
    v41 = v85;
    *(unsigned long *)v26 = (char[8])v31;
    v102 = SUB167(*(unsigned __int128 *)v8,1);
    v101 = SUB161(*(unsigned __int128 *)v8,0);
    v104 = SUB167(*(unsigned __int128 *)v8,9);
    v103 = SUB161(*(unsigned __int128 *)v8,8);
label_100023210:
    v160 = v94;
    v161 = v95;
    v162 = v96;
    v163 = v97;
    v164 = v132;
    v152 = v90;
    v153 = v121;
    v154 = v122;
    v155 = v123;
    v156 = v124;
    v157 = v91;
    v158 = v92;
    v159 = v93;
    v142 = CONCAT71(v110,v109);
    v141 = (undefined7)(CONCAT26(v108,CONCAT42(v107,CONCAT11(v106,v105))) >> 8);
    v140 = v105;
    v144 = v112;
    v143 = v111;
    v147 = v115;
    v146 = v114;
    v145 = v113;
    v148 = v86;
    v149 = (long)v87;
    v150 = v88;
    v151 = v89;
    memcpy(&v3[1],&v102,7);
    v3[0] = v101;
    v3[8] = v103;
    memcpy(&v3[9],&v104,7);
    memcpy(&v25,&v26,0x10);
    v35 = SUB168(*(unsigned __int128 *)v3,8);
    v139 = v102;
    v39 = v101;
    v116 = v86;
    v117 = v87;
    v118 = v88;
    v119 = v89;
    v120 = v90;
    v125 = v91;
    v126 = v92;
    v127 = v93;
    v128 = v94;
    v129 = v95;
    v130 = v96;
    v131 = v97;
    __RNvCs40CL2fjZNU_5delta3run(&v40,v25);
    if ((char)v40 != '\x01')
      return (unsigned long)((unsigned char *)&v40)[1];
    v29 = (char *)v198;
  }
  v47 = __RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout();
  *(unsigned long *)v25 = v47;
  v47 = __RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(v25);
  *(unsigned long *)v26 = (char[8])v47;
  v63 = __RINvCs40CL2fjZNU_5delta14report_failureNtNtNtCs82bWklYMk3w_3std2io5stdio10StdoutLockEB2_(&v29,v65,v73 & 1,v26);
  v2 = *(int *)((long)*(unsigned long *)v26 + 0x10);
  *(int *)((long)*(unsigned long *)v26 + 0x10) = v2 + -1;
  if (!(v2 + -1)) {
    *(unsigned long *)((long)*(unsigned long *)v26 + 8) = 0;
    __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*(unsigned long *)*(unsigned long *)v26);
  }
  __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v29);
  return v63;
}