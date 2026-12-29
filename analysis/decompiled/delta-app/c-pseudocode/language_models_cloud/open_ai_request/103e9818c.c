// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: language_models_cloud::open_ai_request
// Address: 0x103e9818c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCsdzX1M7stki_21language_models_cloud15open_ai_request(struct_82 *a0,void *a1,char (*a2)[16],unsigned long a3,unsigned long a4,unsigned long a5,unsigned long a6,unsigned long a7)
{
  long v1; // x25 | x8 | x9
  char v2; // stack - 0x157 | w22 | w9
  long v3; // x9
  unsigned long v4; // x1
  unsigned char v5; // w23
  unsigned char v6; // w24
  char v7; // stack - 0x158 | w8
  unsigned long v8; // d0 | ram 0x109781320 | stack - 0x150
  long v9; // stack - 0x2b0 | x20
  char v10 [16]; // q0 | stack - 0x130
  char v11 [328]; // stack - 0x2a0
  unsigned int v12; // w0 | w22
  unsigned long v13; // x0
  long v14; // x25 | x8
  long v15; // x24 | x9
  long v16; // stack - 0x2a8 | x24
  char v17; // stack - 0x158 | w8
  char v18; // stack - 0x157 | w9
  unsigned int v19; // stack - 0x156 | w10
  unsigned short v20; // stack - 0x152 | w10
  unsigned long v21; // q0 | ram 0x109781328 | stack - 0x148
  unsigned long v22; // ram 0x109781330 | stack - 0x140 | x10
  char v23 [16]; // q1 | stack - 0x120
  unsigned long v24; // d0 | stack - 0x110
  unsigned long v25; // q0 | stack - 0x108
  unsigned long v26; // d1 | stack - 0x100
  unsigned long v27; // q1 | stack - 0xf8
  unsigned long v28; // d0 | stack - 0xf0
  unsigned long v29; // q0 | stack - 0xe8
  unsigned long v30; // d1 | stack - 0xe0
  unsigned long v31; // q1 | stack - 0xd8
  unsigned long v32; // d0 | stack - 0xd0
  unsigned long v33; // q0 | stack - 0xc8
  unsigned long v34; // d1 | stack - 0xc0
  unsigned long v35; // q1 | stack - 0xb8
  unsigned long v36; // d0 | stack - 0xb0
  unsigned long v37; // q0 | stack - 0xa8
  unsigned long v38; // d1 | stack - 0xa0
  unsigned long v39; // q1 | stack - 0x98
  unsigned long v40; // d0 | stack - 0x90
  unsigned long v41; // q0 | stack - 0x88
  unsigned long v42; // d1 | stack - 0x80
  unsigned long v43; // q1 | stack - 0x78
  unsigned long v44; // d0 | stack - 0x70
  unsigned long v45; // q0 | stack - 0x68
  unsigned long v46; // stack - 0x60 | x10
  
  v5 = a2[0xd][0];
  v6 = ((unsigned char *)a1)[0x7b];
  if (*(long *)a2[0xb] != -1) { // branch-flip
    v13 = __RNvXs21_Cs275vtTs9oZI_19language_model_coreNtB6_15ReasoningEffortINtNtCs8Mbv00yxnRz_4core7convert7TryFromReE8try_from(*(unsigned long *)&a2[0xb][8],*(unsigned long *)a2[0xc]);
    v12 = v13;
    if (!(v13 & 0xff))
      v12 = 0xffffffff;
  }
  else {
    v12 = 0xff;
  }
  v14 = ((long *)a1)[6];
  v1 = ((long *)a1)[7] * 0x28;
  do {
    v15 = v1;
    if (!v15) break;
    v1 = v14 + 0x28;
    v3 = *(long *)(v14 + 0x10);
    v4 = *(unsigned long *)(v14 + 0x18);
    v14 = v1;
    v1 = v15 + -0x28;
  } while (__RNvXs21_Cs275vtTs9oZI_19language_model_coreNtB6_15ReasoningEffortINtNtCs8Mbv00yxnRz_4core7convert7TryFromReE8try_from(v3 + 0x10,v4) & 0xff);
  v8 = dat_109781320;
  v21 = dat_109781328;
  v22 = dat_109781330;
  v40 = *(unsigned long *)a2[10];
  v41 = *(unsigned long *)&a2[10][8];
  v42 = *(unsigned long *)a2[0xb];
  v43 = *(unsigned long *)&a2[0xb][8];
  v44 = *(unsigned long *)a2[0xc];
  v45 = *(unsigned long *)&a2[0xc][8];
  v46 = *(unsigned long *)a2[0xd];
  v32 = *(unsigned long *)a2[6];
  v33 = *(unsigned long *)&a2[6][8];
  v34 = *(unsigned long *)a2[7];
  v35 = *(unsigned long *)&a2[7][8];
  v36 = *(unsigned long *)a2[8];
  v37 = *(unsigned long *)&a2[8][8];
  v38 = *(unsigned long *)a2[9];
  v39 = *(unsigned long *)&a2[9][8];
  v24 = *(unsigned long *)a2[2];
  v25 = *(unsigned long *)&a2[2][8];
  v26 = *(unsigned long *)a2[3];
  v27 = *(unsigned long *)&a2[3][8];
  v28 = *(unsigned long *)a2[4];
  v29 = *(unsigned long *)&a2[4][8];
  v30 = *(unsigned long *)a2[5];
  v31 = *(unsigned long *)&a2[5][8];
  *(unsigned __int128 *)v10 = *a2;
  *(unsigned __int128 *)v23 = a2[1];
  __RNvNtCs6bkl8SmslFi_7open_ai10completion21into_open_ai_response(&v9,v10,((long *)a1)[0xb] + 0x10,((unsigned long *)a1)[0xc],(unsigned char)((char *)a1)[0x80],1,0,a7,0xff,v15 != 0,&v8);
  if (v9 != 2) {
    memcpy(a0->field_0x10,v11,0x148);
    *(unsigned int *)a0->field_0x15a = v19;
    a0->field_0x15e = v20;
    v7 = 0;
    v2 = v12;
    if (!(v5 & v6 & ((v12 ^ 0xffffffff) & 0xff) != 0)) {
      v7 = v17;
      v2 = v18;
    }
    a0->field_0x158 = v7;
    a0->field_0x159 = v2;
  }
  a0->field_0x0 = v9;
  a0->field_0x8 = v16;
  return;
}
