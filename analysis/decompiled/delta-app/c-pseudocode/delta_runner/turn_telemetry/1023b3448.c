// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::turn_telemetry::TurnTelemetryAccumulator>::new
// Address: 0x1023b3448; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs9gzNNEMJy83_12delta_runner14turn_telemetryNtB2_24TurnTelemetryAccumulator3new(unsigned long *a0,unsigned long a1,char *a2,char (*a3)[16]) // return-dupe
{
  unsigned long v1; // stack - 0x2e0 | stack - 0x7f8 | x24
  unsigned long *v2; // d0 | stack - 0x2b8 | stack - 0x7d0 | x21
  char v3; // stack - 0x258 | stack - 0x2b8 | w23 | w8
  undefined7 v4; // stack - 0x257
  char v5; // stack - 0x250
  undefined7 v6; // stack - 0x24f
  char v7; // stack - 0x248
  int v8; // stack - 0x247 | w12
  undefined3 v9; // stack - 0x243
  unsigned long v10; // stack - 0x208 | stack - 0x210
  unsigned long v11; // stack - 0x200 | stack - 0x208
  unsigned long v12; // stack - 0x1f8 | stack - 0x200
  unsigned long v13; // stack - 0x1f0 | stack - 0x1f8
  unsigned long v14; // stack - 0x1e8 | stack - 0x1f0
  unsigned long v15; // stack - 0x198
  unsigned long v16; // stack - 0x190 | stack - 0x1e8
  unsigned long v17; // stack - 0x188 | stack - 0x190
  unsigned long v18; // stack - 0x180 | stack - 0x188
  unsigned long v19; // stack - 0x178 | stack - 0x180
  unsigned long v20; // stack - 0x170 | stack - 0x178
  unsigned long v21; // stack - 0x160 | stack - 0x170
  unsigned long v22; // stack - 0x158 | stack - 0x160
  unsigned long v23; // stack - 0x150 | stack - 0x158
  unsigned long v24; // stack - 0x148 | stack - 0x150
  unsigned long v25; // stack - 0x140 | stack - 0x148
  unsigned long v26; // stack - 0x138 | stack - 0x140
  unsigned long v27; // stack - 0x130 | stack - 0x138
  unsigned long v28; // stack - 0x128 | stack - 0x130
  unsigned long v29; // stack - 0x120 | stack - 0x128
  unsigned long v30; // stack - 0x118 | stack - 0x120
  unsigned long v31; // stack - 0x110 | stack - 0x118
  unsigned long v32; // stack - 0x108 | stack - 0x110
  unsigned long v33; // stack - 0x100 | stack - 0x108
  unsigned long v34; // stack - 0x100 | stack - 0xf8
  unsigned long v35; // stack - 0xf0 | stack - 0xf8
  unsigned long v36; // stack - 0xe8 | stack - 0xf0
  unsigned long v37; // stack - 0xe0 | stack - 0xe8
  unsigned long v38; // stack - 0xd8 | stack - 0xe0
  unsigned long v39; // stack - 0xd0 | stack - 0xd8
  unsigned long v40; // stack - 0xc8 | stack - 0xd0
  unsigned long v41; // stack - 0xc0 | stack - 0xc8
  unsigned long v42; // stack - 0xb8 | stack - 0xc0
  unsigned long v43; // stack - 0xb0 | stack - 0xb8
  unsigned long v44; // stack - 0xa8 | stack - 0xb0
  unsigned long v45; // stack - 0xa0 | stack - 0xa8
  unsigned long v46; // stack - 0x98 | stack - 0xa0
  char v47 [16]; // stack - 0x80
  unsigned long v48; // stack - 0x98
  unsigned long v49; // stack - 0x508
  unsigned long v50; // stack - 0x2e0
  unsigned long v51; // stack - 0x2d8
  unsigned long v52; // stack - 0x2d0
  unsigned long v53; // stack - 0x2c8
  unsigned long v54; // stack - 0x2c0
  unsigned long v55; // stack - 0x2b8
  unsigned long v56; // stack - 0x2b0
  unsigned long v57; // stack - 0x2a8
  unsigned long v58; // stack - 0x2a0
  unsigned long v59; // stack - 0x298
  unsigned long v60; // stack - 0x290
  unsigned long v61; // stack - 0x288
  unsigned long v62; // stack - 0x280
  unsigned long v63; // stack - 0x278
  unsigned long v64; // stack - 0x270
  unsigned long v65; // stack - 0x268
  unsigned long v66; // stack - 0x260
  char v67; // stack - 0x258
  undefined7 v68; // stack - 0x257
  char v69; // stack - 0x250
  undefined7 v70; // stack - 0x24f
  char v71; // stack - 0x248
  unsigned int v72; // stack - 0x247
  undefined3 v73; // stack - 0x243
  unsigned long v74; // stack - 0x240
  unsigned long v75; // stack - 0x238
  unsigned long v76; // stack - 0x230
  unsigned long v77; // stack - 0x228
  unsigned long v78; // stack - 0x220
  unsigned long v79; // stack - 0x218
  unsigned long v80; // stack - 0x210
  unsigned long v81; // stack - 0x208
  unsigned long v82; // stack - 0x200
  unsigned long v83; // stack - 0x1f8
  unsigned long v84; // stack - 0x1f0
  unsigned long v85; // stack - 0x1e8
  unsigned long v86; // stack - 0x1b0
  unsigned long v87; // stack - 0x1a8
  unsigned long v88; // stack - 0x1a0
  unsigned long v89; // stack - 0x198
  unsigned long v90; // stack - 0x190
  unsigned long v91; // stack - 0x188
  unsigned long v92; // stack - 0x180
  unsigned long v93; // stack - 0x178
  unsigned long v94; // stack - 0x170
  unsigned long v95; // stack - 0x168
  unsigned long v96; // stack - 0x160
  unsigned long v97; // stack - 0x158
  unsigned long v98; // stack - 0x150
  unsigned long v99; // stack - 0x148
  unsigned long v100; // stack - 0x140
  unsigned long v101; // stack - 0x138
  unsigned long v102; // stack - 0x130
  unsigned long v103; // stack - 0x128
  unsigned long v104; // stack - 0x120
  unsigned long v105; // stack - 0x118
  unsigned long v106; // stack - 0x110
  unsigned long v107; // stack - 0x108
  unsigned long v108; // stack - 0x100
  unsigned long v109; // stack - 0xf8
  unsigned long v110; // stack - 0xf0
  unsigned long v111; // stack - 0xe8
  unsigned long v112; // stack - 0xe0
  unsigned long v113; // stack - 0xd8
  unsigned long v114; // stack - 0xd0
  unsigned long v115; // stack - 0xc8
  unsigned long v116; // stack - 0xc0
  unsigned long v117; // stack - 0xb8
  unsigned long v118; // stack - 0xb0
  unsigned long v119; // stack - 0xa8
  unsigned long v120; // stack - 0xa0
  unsigned long v121; // stack - 0x98
  undefined16 v122; // stack - 0x90
  undefined16 v123; // stack - 0x80
  unsigned long v124; // stack - 0x2e0
  unsigned long v125; // stack - 0x2d8
  unsigned long v126; // stack - 0x2d0
  unsigned long v127; // stack - 0x2c8
  unsigned long v128; // stack - 0x2c0
  unsigned long v129; // stack - 0x2b8
  unsigned long v130; // stack - 0x2b0
  unsigned long v131; // stack - 0x2a8
  unsigned long v132; // stack - 0x2a0
  unsigned long v133; // stack - 0x298
  unsigned long v134; // stack - 0x290
  unsigned long v135; // stack - 0x288
  unsigned long v136; // stack - 0x280
  unsigned long v137; // stack - 0x278
  unsigned long v138; // stack - 0x270
  unsigned long v139; // stack - 0x268
  unsigned long v140; // stack - 0x260
  char v141; // stack - 0x258
  undefined7 v142; // stack - 0x257
  char v143; // stack - 0x250
  undefined7 v144; // stack - 0x24f
  char v145; // stack - 0x248
  unsigned int v146; // stack - 0x247
  undefined3 v147; // stack - 0x243
  unsigned long v148; // stack - 0x240
  unsigned long v149; // stack - 0x238
  unsigned long v150; // stack - 0x230
  unsigned long v151; // stack - 0x228
  unsigned long v152; // stack - 0x220
  unsigned long v153; // stack - 0x218
  unsigned long v154; // stack - 0x210
  unsigned long v155; // stack - 0x208
  unsigned long v156; // stack - 0x200
  unsigned long v157; // stack - 0x1f8
  unsigned long v158; // stack - 0x1f0
  unsigned long v159; // stack - 0x1e8
  unsigned long v160; // stack - 0x1b0
  unsigned long v161; // stack - 0x1a8
  unsigned long v162; // stack - 0x1a0
  unsigned long v163; // stack - 0x198
  unsigned long v164; // stack - 0x190
  unsigned long v165; // stack - 0x188
  unsigned long v166; // stack - 0x180
  unsigned long v167; // stack - 0x178
  unsigned long v168; // stack - 0x170
  unsigned long v169; // stack - 0x168
  unsigned long v170; // stack - 0x160
  unsigned long v171; // stack - 0x158
  unsigned long v172; // stack - 0x150
  unsigned long v173; // stack - 0x148
  unsigned long v174; // stack - 0x140
  unsigned long v175; // stack - 0x138
  unsigned long v176; // stack - 0x130
  unsigned long v177; // stack - 0x128
  unsigned long v178; // stack - 0x120
  unsigned long v179; // stack - 0x118
  unsigned long v180; // stack - 0x110
  unsigned long v181; // stack - 0x108
  unsigned long v182; // stack - 0x100
  unsigned long v183; // stack - 0xf8
  unsigned long v184; // stack - 0xf0
  unsigned long v185; // stack - 0xe8
  unsigned long v186; // stack - 0xe0
  unsigned long v187; // stack - 0xd8
  unsigned long v188; // stack - 0xd0
  unsigned long v189; // stack - 0xc8
  unsigned long v190; // stack - 0xc0
  unsigned long v191; // stack - 0xb8
  unsigned long v192; // stack - 0xb0
  unsigned long v193; // stack - 0xa8
  unsigned long v194; // stack - 0xa0
  unsigned long v195; // stack - 0x98
  undefined16 v196; // stack - 0x90
  undefined16 v197; // stack - 0x80
  unsigned long v198; // stack - 0x2e0
  unsigned long v199; // stack - 0x2d8
  unsigned long v200; // stack - 0x2d0
  unsigned long v201; // stack - 0x2c8
  unsigned long v202; // stack - 0x2c0
  unsigned long v203; // stack - 0x2b8
  unsigned long v204; // stack - 0x2b0
  unsigned long v205; // stack - 0x2a8
  unsigned long v206; // stack - 0x2a0
  unsigned long v207; // stack - 0x298
  unsigned long v208; // stack - 0x290
  unsigned long v209; // stack - 0x288
  unsigned long v210; // stack - 0x280
  unsigned long v211; // stack - 0x278
  unsigned long v212; // stack - 0x270
  unsigned long v213; // stack - 0x268
  unsigned long v214; // stack - 0x260
  char v215; // stack - 0x258
  undefined7 v216; // stack - 0x257
  char v217; // stack - 0x250
  undefined7 v218; // stack - 0x24f
  char v219; // stack - 0x248
  unsigned int v220; // stack - 0x247
  undefined3 v221; // stack - 0x243
  unsigned long v222; // stack - 0x240
  unsigned long v223; // stack - 0x238
  unsigned long v224; // stack - 0x230
  unsigned long v225; // stack - 0x228
  unsigned long v226; // stack - 0x220
  unsigned long v227; // stack - 0x218
  unsigned long v228; // stack - 0x210
  unsigned long v229; // stack - 0x208
  unsigned long v230; // stack - 0x200
  unsigned long v231; // stack - 0x1f8
  unsigned long v232; // stack - 0x1f0
  unsigned long v233; // stack - 0x1e8
  unsigned long v234; // stack - 0x1b0
  unsigned long v235; // stack - 0x1a8
  unsigned long v236; // stack - 0x1a0
  unsigned long v237; // stack - 0x198
  unsigned long v238; // stack - 0x190
  unsigned long v239; // stack - 0x188
  unsigned long v240; // stack - 0x180
  unsigned long v241; // stack - 0x178
  unsigned long v242; // stack - 0x170
  unsigned long v243; // stack - 0x168
  unsigned long v244; // stack - 0x160
  unsigned long v245; // stack - 0x158
  unsigned long v246; // stack - 0x150
  unsigned long v247; // stack - 0x148
  unsigned long v248; // stack - 0x140
  unsigned long v249; // stack - 0x138
  unsigned long v250; // stack - 0x130
  unsigned long v251; // stack - 0x128
  unsigned long v252; // stack - 0x120
  unsigned long v253; // stack - 0x118
  unsigned long v254; // stack - 0x110
  unsigned long v255; // stack - 0x108
  unsigned long v256; // stack - 0x100
  unsigned long v257; // stack - 0xf8
  unsigned long v258; // stack - 0xf0
  unsigned long v259; // stack - 0xe8
  unsigned long v260; // stack - 0xe0
  unsigned long v261; // stack - 0xd8
  unsigned long v262; // stack - 0xd0
  unsigned long v263; // stack - 0xc8
  unsigned long v264; // stack - 0xc0
  unsigned long v265; // stack - 0xb8
  unsigned long v266; // stack - 0xb0
  unsigned long v267; // stack - 0xa8
  unsigned long v268; // stack - 0xa0
  unsigned long v269; // stack - 0x98
  undefined16 v270; // stack - 0x90
  undefined16 v271; // stack - 0x80
  char *v272; // stack - 0x6c88 | x21
  char v273 [72]; // stack - 0x730
  long v274; // stack - 0x6c80 | x8
  char *v275; // stack - 0x6c88 | x1 | x21 | x8
  unsigned long v276 [16]; // stack - 0x7c0
  unsigned long v277; // d1 | stack - 0x2e0 | stack - 0x7f8 | x24 | x8
  unsigned long v278; // d0 | q1 | stack - 0x2d8 | stack - 0x7f0 | x8
  unsigned long v279; // d0 | stack - 0x1b0 | stack - 0x90
  unsigned long v280; // q0 | stack - 0x2b0 | stack - 0x7c8 | x8
  char v281 [128]; // stack - 0x3a30
  long *v282; // stack - 0x598 | x8
  long *v283; // stack - 0x570 | x8
  char v284 [336]; // stack - 0x6e8
  long *v285; // stack - 0x548 | x8
  long *v286; // stack - 0x540 | x8
  long *v287; // stack - 0x538 | x8
  long *v288; // stack - 0x530 | x8
  long *v289; // stack - 0x528 | x8
  long *v290; // stack - 0x520 | x8
  long *v291; // stack - 0x590 | x8
  long *v292 [2]; // stack - 0x588 | x8
  long *v293; // stack - 0x518 | x8
  long *v294; // stack - 0x568 | x8
  long *v295 [2]; // stack - 0x560 | x8
  char v296 [128]; // stack - 0x6c50
  long v297 [77]; // stack - 0x6bd0
  unsigned long v298 [289]; // stack - 0x6968
  long v299 [77]; // stack - 0x39b0
  unsigned long v300 [1505]; // stack - 0x3748
  unsigned long v301; // tmp_ldxn | x8
  unsigned long v302; // tmp_ldxn | x8
  unsigned long v303; // tmp_ldxn | x8
  long v304; // tmp_ldxn | x8
  unsigned int v305; // stack - 0x3a48 | stack - 0x6c68 | w0 | w8
  unsigned long v306; // q0 | stack - 0x1b0 | x0 | x24
  long v307; // stack - 0x4e8 | stack - 0x510 | stack - 0x550 | stack - 0x578 | tmp_ldxn | x20 | x22 | x8 | x9
  unsigned long *v308; // x22
  char v309; // w25
  unsigned long v310; // d0 | d2 | stack - 0x240 | stack - 0x2d8 | stack - 0x2e0 | stack - 0x7f0 | stack - 0x7f8 | stack - 0xf0 | x24 | x8
  unsigned long v311; // d0 | q0 | stack - 0x190 | stack - 0x2d0 | stack - 0x2d8 | stack - 0x2e0 | stack - 0x7e8 | stack - 0x7f0
  unsigned long v312; // d0 | d1 | q0 | stack - 0x150 | stack - 0x2a0 | stack - 0x2c8 | stack - 0x2d0 | stack - 0x7e0 | stack - 0x7e8
  unsigned long v313; // d1 | q0 | q1 | stack - 0x108 | stack - 0x258 | stack - 0x2c0 | stack - 0x2c8 | stack - 0x7d8 | stack - 0x7e0
  unsigned long v314; // q0 | q1 | q2 | stack - 0x238 | stack - 0x2b0 | stack - 0x2c0 | stack - 0x7c8 | stack - 0x7d8 | stack - 0xe8
  unsigned long v315; // q0 | stack - 0x188 | stack - 0x2a8 | stack - 0x2b0 | stack - 0x2d8 | stack - 0x7c8
  unsigned long v316; // q0 | stack - 0x148 | stack - 0x298 | stack - 0x2a0 | stack - 0x2a8
  unsigned long v317; // d1 | stack - 0x100 | stack - 0x250 | stack - 0x298 | stack - 0x2a0
  unsigned long v318; // d1 | d3 | stack - 0x230 | stack - 0x290 | stack - 0x298 | stack - 0xe0
  unsigned long v319; // d1 | stack - 0x180 | stack - 0x288 | stack - 0x290 | stack - 0x2d0
  unsigned long v320; // d1 | stack - 0x140 | stack - 0x280 | stack - 0x288 | stack - 0x290
  unsigned long v321; // d1 | stack - 0x1a8
  char v322 [16]; // q1 | stack - 0x90
  unsigned long v323; // q1 | stack - 0x248 | stack - 0x278 | stack - 0x280 | stack - 0xf8
  unsigned long v324; // q1 | q3 | stack - 0x228 | stack - 0x270 | stack - 0x278 | stack - 0xd8
  unsigned long v325; // q1 | stack - 0x178 | stack - 0x268 | stack - 0x270 | stack - 0x2c8 | x8
  unsigned long v326; // q1 | stack - 0x138 | stack - 0x260 | stack - 0x268 | stack - 0x288 | x8
  unsigned long v327; // q1 | stack - 0x1a0
  unsigned long v328; // d2 | stack - 0x170 | stack - 0x240 | stack - 0x260 | stack - 0x2c0 | x8
  unsigned long v329; // d2 | stack - 0x130 | stack - 0x238 | stack - 0x240 | stack - 0x280
  unsigned long *v330; // d0 | q1 | q2 | stack - 0x168 | stack - 0x2b8 | stack - 0x7d0 | x27 | x8 | x9
  unsigned long v331; // q2 | stack - 0x128 | stack - 0x230 | stack - 0x238 | stack - 0x278
  unsigned long v332; // d3 | stack - 0x160 | stack - 0x228 | stack - 0x230 | stack - 0x2b0
  unsigned long v333; // d3 | stack - 0x120 | stack - 0x220 | stack - 0x228 | stack - 0x270
  unsigned long v334; // q3 | stack - 0x158 | stack - 0x218 | stack - 0x220 | stack - 0x2a8
  unsigned long v335; // q3 | stack - 0x118 | stack - 0x210 | stack - 0x218 | stack - 0x268
  char v336 [12]; // w1:x0
  unsigned long v337; // stack - 0x6c78
  long v338; // stack - 0x6c70 | x9
  unsigned int v339; // stack - 0x6c68 | w8
  unsigned long v340; // stack - 0x6060
  unsigned int v341; // stack - 0x3a48 | w8
  unsigned long v342; // stack - 0x840 | x8
  long v343; // stack - 0x838 | x8
  unsigned long v344; // stack - 0x830
  unsigned long v345; // stack - 0x828
  unsigned long v346; // stack - 0x820
  unsigned long v347; // d1 | stack - 0x2e0 | stack - 0x7f8 | x24 | x8
  unsigned long v348; // d0 | q1 | stack - 0x2d8 | stack - 0x7f0 | x8
  unsigned long v349; // d0 | q0 | stack - 0x2d0 | stack - 0x7e8
  unsigned long v350; // d1 | q0 | stack - 0x2c8 | stack - 0x7e0
  unsigned long v351; // d1 | q1 | stack - 0x2c0 | stack - 0x7d8
  unsigned long *v352; // d0 | q1 | stack - 0x2b8 | stack - 0x7d0 | x9
  unsigned long v353; // q0 | stack - 0x2b0 | stack - 0x7c8 | x8
  char **v354; // stack - 0x740 | x8
  char v355; // stack - 0x738
  long v356; // stack - 0x578 | x22
  long v357; // stack - 0x550 | x22
  long v358; // stack - 0x510 | x8
  unsigned long v359; // stack - 0x508
  long v360; // stack - 0x4f8 | x8
  long v361; // stack - 0x4f0 | x8
  long v362; // stack - 0x4e8 | x20
  unsigned long v363; // d0 | q0 | stack - 0x2d0 | stack - 0x7e8
  unsigned long v364; // d1 | q0 | stack - 0x2c8 | stack - 0x7e0
  unsigned long v365; // d1 | q1 | stack - 0x2c0 | stack - 0x7d8
  unsigned long *v366; // d0 | q1 | stack - 0x2b8 | stack - 0x7d0 | w23 | w8 | x21
  unsigned long v367; // stack - 0x2a8
  unsigned long v368; // stack - 0x2a0
  unsigned long v369; // stack - 0x298
  unsigned long v370; // stack - 0x290
  unsigned long v371; // stack - 0x288
  unsigned long v372; // stack - 0x280
  unsigned long v373; // stack - 0x278
  unsigned long v374; // stack - 0x270
  unsigned long v375; // stack - 0x268 | x8
  unsigned long v376; // d0 | stack - 0x110 | stack - 0x260 | x8
  char v377; // stack - 0x258 | w8
  undefined7 v378; // stack - 0x257
  char v379; // stack - 0x250
  undefined7 v380; // stack - 0x24f
  char v381; // stack - 0x248
  int v382; // stack - 0x247 | w12
  undefined3 v383; // stack - 0x243
  unsigned long v384; // stack - 0x240 | w8
  unsigned long v385; // stack - 0x238
  unsigned long v386; // stack - 0x230
  unsigned long v387; // stack - 0x228
  unsigned long v388; // d0 | stack - 0x220 | stack - 0xd0
  unsigned long v389; // q0 | stack - 0x218 | stack - 0xc8
  unsigned long v390; // d1 | stack - 0x210 | stack - 0xc0
  unsigned long v391; // q1 | stack - 0x208 | stack - 0xb8
  unsigned long v392; // d0 | d2 | stack - 0x200 | stack - 0xb0
  unsigned long v393; // q0 | q2 | stack - 0x1f8 | stack - 0xa8
  unsigned long v394; // d1 | d3 | stack - 0x1f0 | stack - 0xa0
  unsigned long v395; // q1 | q3 | stack - 0x1e8 | stack - 0x98
  unsigned long v396; // q0 | stack - 0x1a8 | stack - 0x88
  unsigned long v397; // d1 | stack - 0x1a0 | stack - 0x80
  unsigned long v398; // q1 | stack - 0x198 | stack - 0x78
  unsigned long v399; // stack - 0x190
  unsigned long v400; // stack - 0x188
  unsigned long v401; // stack - 0x180
  unsigned long v402; // stack - 0x178
  unsigned long v403; // stack - 0x170
  unsigned long *v404; // stack - 0x168
  unsigned long v405; // stack - 0x160
  unsigned long v406; // stack - 0x158
  unsigned long v407; // stack - 0x150
  unsigned long v408; // stack - 0x148
  unsigned long v409; // stack - 0x140
  unsigned long v410; // stack - 0x138
  unsigned long v411; // stack - 0x130
  unsigned long v412; // stack - 0x128
  unsigned long v413; // stack - 0x120
  unsigned long v414; // stack - 0x118
  unsigned long v415; // stack - 0x110
  unsigned long v416; // stack - 0x108
  unsigned long v417; // stack - 0x100
  unsigned long v418; // stack - 0xf8
  unsigned long v419; // stack - 0xf0
  unsigned long v420; // stack - 0xe8
  unsigned long v421; // stack - 0xe0
  unsigned long v422; // stack - 0xd8
  unsigned long v423; // stack - 0xd0
  unsigned long v424; // stack - 0xc8
  unsigned long v425; // stack - 0xc0
  unsigned long v426; // stack - 0xb8
  unsigned long v427; // stack - 0xb0
  unsigned long v428; // stack - 0xa8
  unsigned long v429; // stack - 0xa0
  unsigned long v430; // stack - 0x98
  char v431 [16]; // d0 | q0 | stack - 0x2d0 | stack - 0x2d8 | stack - 0x7e8 | stack - 0x7f0 | stack - 0x90
  char v432 [16]; // d1 | q1 | stack - 0x2c0 | stack - 0x2c8 | stack - 0x7d8 | stack - 0x7e0 | stack - 0x80
  
  v340 = 0;
  v275 = a2;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v273);
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot24transcript_anchor_ranges(&v274,v273);
  v355 = 0;
  v354 = &v275;
  while( true ) {
    v1 = v347;
    v347 = 0xfffffffffffffffe;
    if (v1 != 0xfffffffffffffffe) { // branch-flip
      v277 = v1;
      v278 = v348;
      v363 = v349;
      v364 = v350;
      v365 = v351;
      v366 = v352;
      v280 = v353;
    }
    else {
      __RNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB8_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB8_10SeekPrefixE0Cs9gzNNEMJy83_12delta_runner(&v277,&v274);
    }
    v347 = v277;
    if (v1 == 0xffffffffffffffff) break;
    *(unsigned long *)&v431[8] = v312;
    *(unsigned long *)v431 = v311;
    *(unsigned long *)&v432[8] = v314;
    *(unsigned long *)v432 = v313;
    if (v277 == 0xfffffffffffffffe) {
      __RNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB8_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB8_10SeekPrefixE0Cs9gzNNEMJy83_12delta_runner(&v277,&v274);
      v353 = v280;
      v349 = v363;
      v350 = v364;
      v351 = v365;
      v352 = v366;
      v348 = v278;
    }
    v330 = v276;
    if (v277 != 0xffffffffffffffff)
      v330 = v352;
    v388 = v330[8];
    v389 = v330[9];
    v390 = v330[10];
    v391 = v330[0xb];
    v392 = v330[0xc];
    v393 = v330[0xd];
    v394 = v330[0xe];
    v395 = v330[0xf];
    v376 = *v330;
    v313 = v330[1];
    v317 = v330[2];
    v323 = v330[3];
    v378 = (undefined7)(v313 >> 8);
    v377 = v313;
    v380 = (undefined7)(v317 >> 8);
    v379 = (char)v317;
    v383 = (undefined3)(v323 >> 0x28);
    v382 = v323 >> 8;
    v381 = (char)v323;
    v310 = v330[4];
    v314 = v330[5];
    v318 = v330[6];
    v324 = v330[7];
    v311 = *v2;
    v315 = v2[1];
    v319 = v2[2];
    v325 = v2[3];
    v328 = v2[4];
    v330 = (unsigned long *)v2[5];
    v332 = v2[6];
    v334 = v2[7];
    v312 = v2[8];
    v316 = v2[9];
    v320 = v2[10];
    v326 = v2[0xb];
    v329 = v2[0xc];
    v331 = v2[0xd];
    v333 = v2[0xe];
    v335 = v2[0xf];
    v279 = *(unsigned long *)v431;
    v396 = *(unsigned long *)&v431[8];
    v397 = *(unsigned long *)v432;
    v398 = *(unsigned long *)&v432[8];
    v347 = v277;
    memcpy(&v278,&v279,0x120);
    v272 = v275;
    v277 = v1;
    v3 = (char)v366;
    if ((char)v366 == *v275) {
      v305 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&v280,&v275[8]);
      if ((v3 != '\x02') || (!v305)) {
        v305 ^= 1;
        if (v3 == '\x02')
          v305 = 1;
        if (!(v305 & 1)) {
label_1023b3734:
          v309 = 1;
          v355 = 1;
          if ((v1 <= 2) && (v1 == 2))
            (**(void **)(v278 + 0x20))(v365,v363,v364);
          goto label_1023b3780;
        }
      }
      else if (((char)v384 == v272[0x78]) && ((v376 == *(unsigned long *)&v272[0x58] && (v377 == v272[0x60])))) {
        if (v377) { // branch-flip
          if (CONCAT17(v381,v380) == *(long *)&v272[0x69] && CONCAT17(v379,v378) == *(long *)&v272[0x61]) {
label_1023b3714:
            if ((v375 == *(unsigned long *)&v272[0x50]) && (((char *)&v366)[1] == v272[1])) goto label_1023b3734;
          }
        }
        else if ((CONCAT17(v379,v378) == *(long *)&v272[0x61] && CONCAT17(v381,v380) == *(long *)&v272[0x69]) && v382 == *(int *)&v272[0x71]) goto label_1023b3714;
      }
    }
    if (v1 != 2) { // branch-flip
      if (v1 == 1) {
        v309 = 0;
label_1023b3780:
        v305 = v339;
        if (v339) {
          v307 = 0;
          v339 = 0;
          do {
            if (v296[v307] != '\xff')
              (**(void **)(*(long *)((long)v297 + v307) + 0x20))(*(unsigned long *)((long)v297 + v307 + 0x18),*(unsigned long *)((long)v297 + v307 + 8),*(unsigned long *)((long)v297 + v307 + 0x10));
            if (*(unsigned long *)((long)v298 + v307) != 0xffffffffffffffff && 2 <= *(unsigned long *)((long)v298 + v307))
              (**(void **)(*(long *)((long)v298 + v307 + 8) + 0x20))(*(unsigned long *)((long)v298 + v307 + 0x20),*(unsigned long *)((long)v298 + v307 + 0x10),*(unsigned long *)((long)v298 + v307 + 0x18));
            v307 += 800;
          } while (v305 * 800UL - v307);
        }
        if (v342 != 0xffffffffffffffff && 1 < v342)
          (**(void **)(v343 + 0x20))(v346,v344,v345);
        v341 = v305;
        if (v305) {
          v307 = 0;
          v341 = 0;
          do {
            if (v281[v307] != '\xff')
              (**(void **)(*(long *)((long)v299 + v307) + 0x20))(*(unsigned long *)((long)v299 + v307 + 0x18),*(unsigned long *)((long)v299 + v307 + 8),*(unsigned long *)((long)v299 + v307 + 0x10));
            if (*(unsigned long *)((long)v300 + v307) != 0xffffffffffffffff && 2 <= *(unsigned long *)((long)v300 + v307))
              (**(void **)(*(long *)((long)v300 + v307 + 8) + 0x20))(*(unsigned long *)((long)v300 + v307 + 0x20),*(unsigned long *)((long)v300 + v307 + 0x10),*(unsigned long *)((long)v300 + v307 + 0x18));
            v307 += 800;
          } while (v305 * 800UL - v307);
        }
        if (v347 == 2)
          (**(void **)(v348 + 0x20))(v351,v349,v350);
        v307 = *v282;
        *v282 = v307 + -1;
        if (!(v307 + -1))
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1C_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB35_16transcript_index17TranscriptSummaryENtNtBI_9allocator11RcAllocatorEE9drop_slowB35_(&v282);
        if (v291) {
          v307 = *v291;
          *v291 = v307 + -1;
          if (v307 + -1) { // branch-flip
            v307 = *v292[0] + -1;
            *v292[0] = v307;
          }
          else {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBI_5btree11BTreeNodeIdB1J_NtNtBI_9allocator11RcAllocatorEE9drop_slowCsiugNVz9J4Up_9redaction(&v291);
            v307 = *v292[0] + -1;
            *v292[0] = v307;
          }
          if (!v307)
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtBI_5btree11BTreeNodeIdNtNtBI_9allocator11RcAllocatorEE9drop_slowCs15iMtICOo7S_15inline_terminal(v292);
        }
        if (v307) {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtBG_5btree11BTreeNodeIdB1F_EECs9gzNNEMJy83_12delta_runner(v307);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtBG_5btree11BTreeNodeIdEECs9gzNNEMJy83_12delta_runner(v307 + 0x28);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v307,0x58,8);
        }
        if ((v293) && (v307 = *v293, *v293 = v307 + -1, !(v307 + -1))) {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtB7_3vec3VecB1J_ENtNtBI_9allocator11RcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(&v293);
          v307 = *v283 + -1;
          *v283 = v307;
        }
        else {
          v307 = *v283 + -1;
          *v283 = v307;
        }
        if (!v307)
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1C_13buffer_anchor12BufferAnchorNtCswNYa5su7Pa_12agent_skills5SkillENtNtBI_9allocator11RcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(&v283);
        if (v294) {
          v307 = *v294;
          *v294 = v307 + -1;
          if (v307 + -1) { // branch-flip
            v307 = *v295[0] + -1;
            *v295[0] = v307;
          }
          else {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBI_5btree11BTreeNodeIdB1J_NtNtBI_9allocator11RcAllocatorEE9drop_slowCsiugNVz9J4Up_9redaction(&v294);
            v307 = *v295[0] + -1;
            *v295[0] = v307;
          }
          if (!v307)
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtBI_5btree11BTreeNodeIdNtNtBI_9allocator11RcAllocatorEE9drop_slowCs15iMtICOo7S_15inline_terminal(v295);
        }
        if (v307) {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtBG_5btree11BTreeNodeIdB1F_EECs9gzNNEMJy83_12delta_runner(v307);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtBG_5btree11BTreeNodeIdEECs9gzNNEMJy83_12delta_runner(v307 + 0x28);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v307,0x58,8);
        }
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4text4TextNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECs9gzNNEMJy83_12delta_runner(v284);
        v307 = *v285;
        *v285 = v307 + -1;
        LORelease();
        if (v307 != 1) { // branch-flip
          v307 = *v286;
          *v286 = v307 + -1;
          LORelease();
        }
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdNtNtCsd3o7nXBhynO_6thread15message_segment18AgentActorMetadataNtNtBL_9allocator12ArcAllocatorEE9drop_slowB2u_(&v285);
          v307 = *v286;
          *v286 = v307 + -1;
          LORelease();
        }
        if (v302 != 1) { // branch-flip
          v307 = *v287;
          *v287 = v307 + -1;
          LORelease();
        }
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtCsd3o7nXBhynO_6thread20CommentSummaryHeaderNtNtBL_9allocator12ArcAllocatorEE9drop_slowB2H_(&v286);
          v307 = *v287;
          *v287 = v307 + -1;
          LORelease();
        }
        if (v301 != 1) { // branch-flip
          v307 = *v288;
          *v288 = v307 + -1;
          LORelease();
        }
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtBJ_10CowHashMapNtNtB1Q_5delta7ActorIduNtNtBL_9allocator12ArcAllocatorEB3k_EE9drop_slowCsd3o7nXBhynO_6thread(&v287);
          v307 = *v288;
          *v288 = v307 + -1;
          LORelease();
        }
        if (v303 != 1) { // branch-flip
          v307 = *v289;
          *v289 = v307 + -1;
          LORelease();
        }
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(&v288);
          v307 = *v289;
          *v289 = v307 + -1;
          LORelease();
        }
        if (v307 != 1) { // branch-flip
          v307 = *v290;
          *v290 = v307 + -1;
          LORelease();
        }
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtBJ_10CowHashMapB1M_uNtNtBL_9allocator12ArcAllocatorEB32_EE9drop_slowCsd3o7nXBhynO_6thread(&v289);
          v307 = *v290;
          *v290 = v307 + -1;
          LORelease();
        }
        if (v307 == 1) {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruNtNtBL_9allocator12ArcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(&v290);
        }
        if (v307 != -1) {
          if (v307)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v307 << 7,8);
          if (v362) {
            v308 = (unsigned long *)(v361 + 0x110);
            v307 = v362;
            do {
              v304 = *(long *)*v308;
              *(long *)*v308 = v304 + -1;
              LORelease();
              if (v304 == 1) {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdE9drop_slowCsd3o7nXBhynO_6thread(v308);
              }
              v308 = &v308[0x27];
              v307 -= 1;
            } while (v307);
          }
          if (v360)
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v361,v360 * 0x138,8);
        }
        v306 = *(unsigned long *)&v275[0x48];
        v321 = *(unsigned long *)&v275[0x50];
        v327 = *(unsigned long *)&v275[0x58];
        a0[0xd] = *(unsigned long *)&v275[0x40];
        a0[0xe] = v306;
        a0[0xf] = v321;
        a0[0x10] = v327;
        v306 = *(unsigned long *)&v275[0x68];
        v321 = *(unsigned long *)&v275[0x70];
        v327 = *(unsigned long *)&v275[0x78];
        a0[0x11] = *(unsigned long *)&v275[0x60];
        a0[0x12] = v306;
        a0[0x13] = v321;
        a0[0x14] = v327;
        v306 = *(unsigned long *)&v275[8];
        v321 = *(unsigned long *)&v275[0x10];
        v327 = *(unsigned long *)&v275[0x18];
        a0[5] = *(unsigned long *)v275;
        a0[6] = v306;
        a0[7] = v321;
        a0[8] = v327;
        v322 = *(char (*)[16])&v275[0x30];
        *(char (*)[16])&a0[9] = *(char (*)[16])&v275[0x20];
        *(char (*)[16])&a0[0xb] = v322;
        v336 = __RNvMNtCs82bWklYMk3w_3std4timeNtB2_7Instant3now();
        v306 = __RNvMs1_NtCsd3o7nXBhynO_6thread6blocksNtB7_6Thread15tool_call_count(a1);
        __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread14repository_ids(&v274,a1);
        *(char (*)[16])&a0[2] = *a3;
        a0[4] = *(unsigned long *)a3[1];
        *a0 = SUB128(v336,0);
        *(int *)&a0[1] = SUB124(v336,8);
        *(char *)&a0[0x17] = v309;
        ((bool *)a0)[0xb9] = v338 != 0;
        a0[0x15] = v306;
        a0[0x16] = 0;
        if (!v274)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v337,v274 << 4,1);
        return;
      }
    }
    else {
      (**(void **)(v278 + 0x20))(v365,v363,v364);
    }
  }
  v309 = 1;
  goto label_1023b3780;
}
