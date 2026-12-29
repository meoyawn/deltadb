// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: language_models_cloud::anthropic_request
// Address: 0x103e98328; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsdzX1M7stki_21language_models_cloud17anthropic_request(struct_79 *a0,void *a1,struct_80 *a2)
{
  int *v1; // x8
  long v2; // x9
  unsigned char v3; // w24
  unsigned long v4; // d0 | ram 0x109781308 | stack - 0x70
  unsigned long *v5; // d0 | stack - 0x150 | x8
  long v6; // stack - 0x268 | x8
  unsigned long v7; // d0 | stack - 0x170 | stack - 0x70
  char v8; // stack - 0x51
  unsigned long v9; // x2
  unsigned int v10; // w3 | w8
  long v11; // stack - 0x260 | x9
  long v12; // d0 | stack - 0x258
  long v13; // q0 | stack - 0x250
  long v14; // d1 | stack - 0x248
  long v15; // q1 | stack - 0x240
  long v16; // d0 | stack - 0x238
  long v17; // q0 | stack - 0x230
  long v18; // d1 | stack - 0x228
  long v19; // q1 | stack - 0x220
  long v20; // d0 | stack - 0x218
  long v21; // q0 | stack - 0x210
  long v22; // d1 | stack - 0x208
  long v23; // q1 | stack - 0x200
  long v24; // d0 | stack - 0x1f8
  long v25; // q0 | stack - 0x1f0
  long v26; // d1 | stack - 0x1e8
  long v27; // q1 | stack - 0x1e0
  long v28; // d0 | stack - 0x1d8
  long v29; // q0 | stack - 0x1d0
  long v30; // d1 | stack - 0x1c8
  long v31; // q1 | stack - 0x1c0
  long v32; // d0 | stack - 0x1b8
  long v33; // q0 | stack - 0x1b0
  long v34; // d1 | stack - 0x1a8
  long v35; // q1 | stack - 0x1a0
  long v36; // d0 | stack - 0x198
  long v37; // q0 | stack - 0x190
  long v38; // d1 | stack - 0x188
  long v39; // q1 | stack - 0x180
  char v40; // stack - 0x178 | w10 | w21
  unsigned int v41; // stack - 0x177 | w11
  undefined3 v42; // stack - 0x173
  unsigned long v43; // q0 | stack - 0x168 | stack - 0x68
  unsigned long v44; // stack - 0x160 | stack - 0x60 | x8
  unsigned long v45; // q0 | stack - 0x148
  char v46 [16]; // q1 | stack - 0x138 | stack - 0x140
  unsigned long v47; // d0 | stack - 0x130
  unsigned long v48; // q0 | stack - 0x128
  unsigned long v49; // d1 | stack - 0x120
  unsigned long v50; // q1 | stack - 0x118
  unsigned long v51; // d0 | stack - 0x110
  unsigned long v52; // q0 | stack - 0x108
  unsigned long v53; // d1 | stack - 0x100
  unsigned long v54; // q1 | stack - 0xf8
  unsigned long v55; // d0 | stack - 0xf0
  unsigned long v56; // q0 | stack - 0xe8
  unsigned long v57; // d1 | stack - 0xe0
  unsigned long v58; // q1 | stack - 0xd8
  unsigned long v59; // d0 | stack - 0xd0
  unsigned long v60; // q0 | stack - 0xc8
  unsigned long v61; // d1 | stack - 0xc0
  unsigned long v62; // q1 | stack - 0xb8
  unsigned long v63; // d0 | stack - 0xb0
  unsigned long v64; // q0 | stack - 0xa8
  unsigned long v65; // d1 | stack - 0xa0
  int *v66; // q1 | stack - 0x98
  unsigned long v67; // d0 | stack - 0x90
  unsigned long v68; // q0 | stack - 0x88
  unsigned long v69; // stack - 0x80 | x8
  unsigned long v70; // q0 | ram 0x109781310 | stack - 0x68
  unsigned long v71; // ram 0x109781318 | stack - 0x60 | x8
  
  v3 = *(unsigned char *)&a2->field_0xd0 & ((unsigned char *)a1)[0x7b];
  if (a2->field_0xb0 == -1) goto label_103e98488;
  v1 = a2->field_0xb8;
  v2 = a2->field_0xc0;
  if (5 <= v2) { // branch-flip
    if (v2 == 5) {
      if (*v1 != 0x67696878 || *(char *)&v1[1] != 'h') goto label_103e98488;
      goto label_103e98410;
    }
    if ((v2 == 6) && (!(*v1 != 0x6964656d || *(short *)&v1[1] != 0x6d75))) goto label_103e98410;
label_103e98488:
    v4 = 0;
    v70 = 1;
    v71 = 0;
    *(unsigned long *)v46 = 0x60000020;
    v5 = &v4;
    v45 = 0x109781510;
    if (__RNvXs0_Cs6RTsA9wDec9_16cloud_llm_clientNtB5_15LanguageModelIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt((long)a1 + 0x58,&v5)) {
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("a Display implementation returned an error unexpectedlyErrordescription() is deprecated; use Display\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n                                                                                                                                called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once stateUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedTokenBuildRequestLayoutErrordescription() is deprecated; use Display",0x37,&v8,0x1097813f8,0x109781540); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v7 = v4;
    v43 = v70;
    v44 = v71;
    v9 = ((unsigned long *)a1)[0xe];
  }
  else {
    if (v2 != 3) { // branch-flip
      if ((v2 != 4) || (*v1 != 0x68676968)) goto label_103e98488;
    }
    else if ((*(short *)v1 != 0x6f6c || ((char *)v1)[2] != 'w') && (*(short *)v1 != 0x616d || ((char *)v1)[2] != 'x')) goto label_103e98488;
label_103e98410:
    v4 = 0;
    v70 = 1;
    v71 = 0;
    *(unsigned long *)v46 = 0x60000020;
    v5 = &v4;
    v45 = 0x109781510;
    if (__RNvXs0_Cs6RTsA9wDec9_16cloud_llm_clientNtB5_15LanguageModelIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt((long)a1 + 0x58,&v5))
      __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed("a Display implementation returned an error unexpectedlyErrordescription() is deprecated; use Display\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n                                                                                                                                called `Result::unwrap()` on an `Err` valueinternal error: entered unreachable code: invalid Once stateUnauthorizedNotSignedInsourceServerErrorstatusInvalidResponseRequestBuildFailedTokenBuildRequestLayoutErrordescription() is deprecated; use Display",0x37,&v8,0x1097813f8,0x109781540);
    v7 = v4;
    v43 = v70;
    v44 = v71;
    v9 = ((unsigned long *)a1)[0xe];
    if (v3 & 1) {
      v10 = 4;
      goto label_103e984e0;
    }
  }
  v10 = 1;
  if (!(v3 & 1))
    v10 = 2;
label_103e984e0:
  v4 = dat_109781308;
  v70 = dat_109781310;
  v71 = dat_109781318;
  v63 = a2->field_0xa0;
  v64 = a2->field_0xa8;
  v65 = a2->field_0xb0;
  v66 = a2->field_0xb8;
  v67 = a2->field_0xc0;
  v68 = a2->field_0xc8;
  v69 = a2->field_0xd0;
  v55 = a2->field_0x60;
  v56 = a2->field_0x68;
  v57 = a2->field_0x70;
  v58 = a2->field_0x78;
  v59 = a2->field_0x80;
  v60 = a2->field_0x88;
  v61 = a2->field_0x90;
  v62 = a2->field_0x98;
  v47 = a2->field_0x20;
  v48 = a2->field_0x28;
  v49 = a2->field_0x30;
  v50 = a2->field_0x38;
  v51 = a2->field_0x40;
  v52 = a2->field_0x48;
  v53 = a2->field_0x50;
  v54 = a2->field_0x58;
  v5 = a2->field_0x0;
  v45 = a2->field_0x8;
  *(unsigned __int128 *)v46 = *&a2->field_0x10;
  __RNvNtCs7j3tK6xlNDT_9anthropic10completion14into_anthropic(&v6,&v5,&v7,v9,v10,0x1000,2,&v4);
  if (v6 != -1) {
    a0->field_0xb0 = v32;
    a0->field_0xb8 = v33;
    a0->field_0xc0 = v34;
    a0->field_0xc8 = v35;
    a0->field_0xd0 = v36;
    a0->field_0xd8 = v37;
    a0->field_0xe0 = v38;
    a0->field_0xe8 = v39;
    a0->field_0x70 = v24;
    a0->field_0x78 = v25;
    a0->field_0x80 = v26;
    a0->field_0x88 = v27;
    a0->field_0x90 = v28;
    a0->field_0x98 = v29;
    a0->field_0xa0 = v30;
    a0->field_0xa8 = v31;
    a0->field_0x30 = v16;
    a0->field_0x38 = v17;
    a0->field_0x40 = v18;
    a0->field_0x48 = v19;
    a0->field_0x50 = v20;
    a0->field_0x58 = v21;
    a0->field_0x60 = v22;
    a0->field_0x68 = v23;
    a0->field_0x10 = v12;
    a0->field_0x18 = v13;
    a0->field_0x20 = v14;
    a0->field_0x28 = v15;
    *(unsigned int *)a0->field_0xf1 = v41;
    a0->field_0xf4 = CONCAT31(v42,((char *)&v41)[3]);
    if (!((char *)a1)[0x7d])
      v40 = 2;
    a0->field_0xf0 = v40;
  }
  a0->field_0x0 = v6;
  a0->field_0x8 = v11;
  return;
}
