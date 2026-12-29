// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::PreparedTrailingUserMessageSeal>::new_ending_after
// Address: 0x105217b40; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs9_Csd3o7nXBhynO_6threadNtB5_31PreparedTrailingUserMessageSeal16new_ending_after(struct_96 *a0,unsigned long a1,struct_97 *a2,long a3)
{
  long v1; // x8
  char v2; // w8
  unsigned long v3; // d0 | d2 | stack - 0x65a0
  unsigned int v4 [6]; // stack - 0x6498 | w8
  char v5; // stack - 0x3278 | w8
  unsigned long v6 [63]; // stack - 0x6798
  long *v7; // x8
  char v8; // w9
  unsigned long *v9; // x21
  unsigned long v10; // x23
  unsigned int *v11; // x24
  unsigned long v12; // q0 | q2 | stack - 0x3270 | stack - 0x6598
  unsigned long v13; // d0 | d1 | stack - 0x3268 | stack - 0x6590
  unsigned long v14; // q0 | q1 | stack - 0x3260 | stack - 0x6588
  char v15 [16]; // d1 | q0 | q1 | stack - 0x3258 | stack - 0x6580
  unsigned long v16; // d0 | d1 | stack - 0x3248 | stack - 0x6570
  unsigned long v17; // q0 | q1 | stack - 0x3240 | stack - 0x6568
  unsigned long v18; // d0 | d2 | stack - 0x3238 | stack - 0x6560
  unsigned long v19; // q0 | q2 | stack - 0x3230 | stack - 0x6558
  unsigned long v20; // d0 | d1 | stack - 0x3228 | stack - 0x6550
  unsigned long v21; // q0 | q1 | stack - 0x3220 | stack - 0x6548
  unsigned long v22; // d0 | d1 | stack - 0x3218 | stack - 0x6540
  unsigned long v23; // q0 | q1 | stack - 0x3210 | stack - 0x6538
  unsigned long v24; // d0 | d1 | stack - 0x3208 | stack - 0x6530
  unsigned long v25; // q0 | q1 | stack - 0x3200 | stack - 0x6528
  unsigned long v26; // d0 | stack - 0x6520
  unsigned long v27; // q0 | stack - 0x6518
  unsigned long v28; // d1 | stack - 0x6510
  unsigned long v29; // q1 | stack - 0x6508
  unsigned long v30; // d0 | d2 | stack - 0x6500
  unsigned long v31; // q0 | q2 | stack - 0x64f8
  unsigned long v32; // d1 | d3 | stack - 0x64f0
  unsigned long v33; // q1 | q3 | stack - 0x64e8
  unsigned long v34; // d0 | stack - 0x64e0
  unsigned long v35; // q0 | stack - 0x64d8
  unsigned long v36; // d1 | stack - 0x64d0
  unsigned long v37; // q1 | stack - 0x64c8
  unsigned long v38; // d0 | d2 | stack - 0x64c0
  undefined6 v39; // stack - 0x64b8
  unsigned short v40; // stack - 0x64b2
  undefined6 v41; // stack - 0x64b0
  unsigned long v42; // q0 | q3 | stack - 0x64aa
  unsigned int v43; // stack - 0x6480 | w23
  unsigned long v44; // stack - 0x6468
  unsigned long v45; // stack - 0x6050
  undefined7 v46; // stack - 0x3277
  unsigned long v47; // q0 | stack - 0x3270
  unsigned long v48; // d1 | stack - 0x3268
  unsigned long v49; // q1 | stack - 0x3260
  char v50 [16]; // q0 | stack - 0x3258
  unsigned long v51; // d1 | stack - 0x3248
  unsigned long v52; // q1 | stack - 0x3240
  unsigned long v53; // d0 | stack - 0x3238
  unsigned long v54; // q0 | stack - 0x3230
  unsigned long v55; // d1 | stack - 0x3228
  unsigned long v56; // q1 | stack - 0x3220
  unsigned long v57; // d0 | stack - 0x3218
  unsigned long v58; // q0 | stack - 0x3210
  unsigned long v59; // d1 | stack - 0x3208
  unsigned long v60; // q1 | stack - 0x3200
  
  v45 = 0;
  v3 = 0;
  if (((a3) && (__RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot17message_enclosure(v4,a1,a3), v4[0] & 1)) && (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot13create_anchor(&v5,a1,v44,0), v5 != '\xff')) {
    v18 = v53;
    v19 = v54;
    v20 = v55;
    v21 = v56;
    v22 = v57;
    v23 = v58;
    v24 = v59;
    v25 = v60;
    v3 = CONCAT71(v46,v5);
    v12 = v47;
    v13 = v48;
    v14 = v49;
    memcpy(&v15,&v50,0x10);
    v16 = v51;
    v17 = v52;
  }
  else {
    __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10end_anchor(&v3,a1);
  }
  __RNvMsa_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot22source_boundary_cursor(&v5,a1,a2);
  if (CONCAT71(v46,v5) != -1) {
    memcpy(v4,&v5,0x3220);
    v10 = v43;
    if (v43) {
      v7 = (long *)v6[v43 * 100UL + 1];
      if ((*v7 != 1) || ((unsigned long)*(unsigned int *)&v7[2] <= v6[v43 * 100UL]))
        v9 = NULL;
      else {
        v9 = (unsigned long *)&v7[v6[v43 * 100UL] * 0xfe + 4];
      }
      v11 = v4;
      do {
        if (*(char *)&v11[0xc] != '\xff')
          (**(void **)(*(long *)&v11[0x2c] + 0x20))(*(unsigned long *)&v11[0x32],*(unsigned long *)&v11[0x2e],*(unsigned long *)&v11[0x30]);
        if (*(unsigned long *)&v11[0xc6] != 0xffffffffffffffff && 2 <= *(unsigned long *)&v11[0xc6])
          (**(void **)(*(long *)&v11[200] + 0x20))(*(unsigned long *)&v11[0xce],*(unsigned long *)&v11[0xca],*(unsigned long *)&v11[0xcc]);
        v11 = &v11[200];
        v10 -= 1;
      } while (v10);
      if (v9) {
        v1 = 0xf;
        if (0xf <= *v9)
          v1 = *v9 - 0xf;
        if (v1) { // branch-flip
          if (v1 == 0xd) {
            v9 = &v9[1];
            v2 = *(char *)v9;
label_105217dd0:
            v8 = ((char *)v9)[1];
            v26 = *(unsigned long *)((long)v9 + 2);
            v27 = *(unsigned long *)((long)v9 + 10);
            v28 = *(unsigned long *)((long)v9 + 0x12);
            v29 = *(unsigned long *)((long)v9 + 0x1a);
            v30 = *(unsigned long *)((long)v9 + 0x22);
            v31 = *(unsigned long *)((long)v9 + 0x2a);
            v32 = *(unsigned long *)((long)v9 + 0x32);
            v33 = *(unsigned long *)((long)v9 + 0x3a);
            v34 = *(unsigned long *)((long)v9 + 0x42);
            v35 = *(unsigned long *)((long)v9 + 0x4a);
            v36 = *(unsigned long *)((long)v9 + 0x52);
            v37 = *(unsigned long *)((long)v9 + 0x5a);
            v38 = *(unsigned long *)((long)v9 + 0x62);
            v42 = v9[0xf];
            v41 = (undefined6)(v9[0xe] >> 0x10);
            v40 = (unsigned short)((unsigned long)*(unsigned long *)((long)v9 + 0x6a) >> 0x30);
            v39 = (undefined6)*(unsigned long *)((long)v9 + 0x6a);
            goto label_105217d50;
          }
        }
        else {
          v2 = *(char *)&v9[0x35];
          if (v2 != '\xff') {
            v9 = &v9[0x35];
            goto label_105217dd0;
          }
        }
      }
    }
  }
  v2 = a2->field_0x0;
  v8 = a2->field_0x1;
  v34 = *(unsigned long *)&a2->field_0x2[0x40];
  v35 = *(unsigned long *)&a2->field_0x2[0x48];
  v36 = *(unsigned long *)&a2->field_0x2[0x50];
  v37 = *(unsigned long *)&a2->field_0x2[0x58];
  v38 = *(unsigned long *)&a2->field_0x2[0x60];
  v39 = (undefined6)*(unsigned long *)&a2->field_0x2[0x68];
  v42 = a2->field_0x78;
  v41 = (undefined6)((unsigned long)a2->field_0x70 >> 0x10);
  v40 = (unsigned short)a2->field_0x70;
  v26 = *(unsigned long *)a2->field_0x2;
  v27 = *(unsigned long *)&a2->field_0x2[8];
  v28 = *(unsigned long *)&a2->field_0x2[0x10];
  v29 = *(unsigned long *)&a2->field_0x2[0x18];
  v30 = *(unsigned long *)&a2->field_0x2[0x20];
  v31 = *(unsigned long *)&a2->field_0x2[0x28];
  v32 = *(unsigned long *)&a2->field_0x2[0x30];
  v33 = *(unsigned long *)&a2->field_0x2[0x38];
  if (v2 == '\x02')
    v8 = '\x01';
label_105217d50:
  a0->field_0x0 = v2;
  a0->field_0x1 = v8;
  *(unsigned long *)&a0->field_0x2[0x40] = v34;
  *(unsigned long *)&a0->field_0x2[0x48] = v35;
  *(unsigned long *)&a0->field_0x2[0x50] = v36;
  *(unsigned long *)&a0->field_0x2[0x58] = v37;
  *(unsigned long *)&a0->field_0x2[0x60] = v38;
  *(unsigned long *)&a0->field_0x2[0x68] = CONCAT26(v40,v39);
  *(unsigned long *)a0->field_0x2 = v26;
  *(unsigned long *)&a0->field_0x2[8] = v27;
  *(unsigned long *)&a0->field_0x2[0x10] = v28;
  *(unsigned long *)&a0->field_0x2[0x18] = v29;
  *(unsigned long *)&a0->field_0x2[0x20] = v30;
  *(unsigned long *)&a0->field_0x2[0x28] = v31;
  *(unsigned long *)&a0->field_0x2[0x30] = v32;
  *(unsigned long *)&a0->field_0x2[0x38] = v33;
  a0->field_0xe0 = v22;
  a0->field_0xe8 = v23;
  a0->field_0xf0 = v24;
  a0->field_0xf8 = v25;
  a0->field_0xc0 = v18;
  a0->field_0xc8 = v19;
  a0->field_0xd0 = v20;
  a0->field_0xd8 = v21;
  a0->field_0xa0 = *(unsigned long *)v15;
  a0->field_0xa8 = *(unsigned long *)&v15[8];
  a0->field_0xb0 = v16;
  a0->field_0xb8 = v17;
  a0->field_0x80 = v3;
  a0->field_0x88 = v12;
  a0->field_0x90 = v13;
  a0->field_0x98 = v14;
  a0->field_0x70 = CONCAT62(v41,v40);
  a0->field_0x78 = v42;
  return;
}
