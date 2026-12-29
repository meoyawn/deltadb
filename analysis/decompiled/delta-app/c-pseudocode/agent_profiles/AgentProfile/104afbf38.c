// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_profiles::AgentProfile>::layered_with_file
// Address: 0x104afbf38; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs6_CshTRkAf01xzq_14agent_profilesNtB5_12AgentProfile17layered_with_file(unsigned long *a0,char (*a1)[16],char (*a2)[16])
{
  unsigned long v1 [3]; // stack - 0x58 | stack - 0x68 | stack - 0x78 | stack - 0x88 | x9
  long v2; // stack - 0x58 | stack - 0x78 | x1 | x9
  unsigned long v3; // d0 | q0
  unsigned long v4; // d1 | q0
  unsigned long v5; // d1 | q1
  unsigned long v6; // q1
  unsigned long v7; // d2 | q2
  unsigned long v8; // d3 | q2
  unsigned long v9; // q3
  unsigned long v10; // stack - 0x50 | stack - 0x70 | x10
  unsigned long v11; // stack - 0x68 | stack - 0x88 | x9
  unsigned long v12; // stack - 0x60
  long v13; // stack - 0x58 | stack - 0x78 | x9
  unsigned long v14; // stack - 0x50 | stack - 0x70 | x10
  unsigned long v15; // stack - 0x48 | x8
  
  if (*(long *)*a2 != -1) {
    if (*(long *)*a1)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(((unsigned long *)*a1)[1],*(long *)*a1,1);
    *a1 = *a2;
    *(unsigned long *)a1[1] = *(unsigned long *)a2[1];
  }
  if (*(long *)*(char (*)[16])&a2[1][8] != -1) {
    v2 = *(long *)*(char (*)[16])&a1[1][8];
    if (v2)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[2],v2,1);
    *(char (*)[16])&a1[1][8] = *(char (*)[16])&a2[1][8];
    *(unsigned long *)&a1[2][8] = *(unsigned long *)&a2[2][8];
  }
  if (*(long *)*(char (*)[16])&a2[4][8] != -1) {
    v2 = *(long *)a1[3];
    if (v2 != -1 && v2)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[3][8],v2,1);
    a1[3] = *(char (*)[16])&a2[4][8];
    *(unsigned long *)a1[4] = *(unsigned long *)&a2[5][8];
  }
  if (*(long *)a2[3] != -1) {
    v2 = *(long *)*(char (*)[16])&a1[4][8];
    if ((v2 != -1) && (v2))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[5],v2,1);
    *(char (*)[16])&a1[4][8] = a2[3];
    *(unsigned long *)&a1[5][8] = *(unsigned long *)a2[4];
  }
  if (a2[0xc][0] != '\x02')
    a1[0xd][4] = a2[0xc][0];
  v2 = *(long *)a1[6];
  if (v2 != -1) {
    if (v2)
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[6][8],v2,1);
    if (*(long *)&a1[7][8])
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a1[8],*(long *)&a1[7][8],1);
    v2 = *(long *)a1[9];
    if ((v2 != -1) && (v2))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)&a1[9][8],v2,1);
  }
  v2 = *(long *)&a1[10][8];
  if (!v2)
    v15 = 0;
  else {
    v10 = *(unsigned long *)a1[0xb];
    v15 = *(unsigned long *)&a1[0xb][8];
    v1[1] = 0;
    v12 = 0;
    v1[2] = v2;
    v13 = v2;
    v14 = v10;
  }
  v1[0] = (unsigned long)(v2 != 0);
  v11 = v1[0];
  __RNvXsy_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8IntoIterNtNtBb_6string6StringNtCshTRkAf01xzq_14agent_profiles18ProfileModelChoiceENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB1u_(v1);
  v5 = *(unsigned long *)&a2[6][8];
  v3 = *(unsigned long *)a2[7];
  v4 = *(unsigned long *)&a2[7][8];
  *(unsigned long *)a1[6] = *(unsigned long *)a2[6];
  *(unsigned long *)&a1[6][8] = v5;
  *(unsigned long *)a1[7] = v3;
  *(unsigned long *)&a1[7][8] = v4;
  v5 = *(unsigned long *)&a2[8][8];
  v3 = *(unsigned long *)a2[9];
  v4 = *(unsigned long *)&a2[9][8];
  *(unsigned long *)a1[8] = *(unsigned long *)a2[8];
  *(unsigned long *)&a1[8][8] = v5;
  *(unsigned long *)a1[9] = v3;
  *(unsigned long *)&a1[9][8] = v4;
  v3 = *(unsigned long *)&a2[10][8];
  v4 = *(unsigned long *)a2[0xb];
  v5 = *(unsigned long *)&a2[0xb][8];
  *(unsigned long *)a1[10] = *(unsigned long *)a2[10];
  *(unsigned long *)&a1[10][8] = v3;
  *(unsigned long *)a1[0xb] = v4;
  *(unsigned long *)&a1[0xb][8] = v5;
  v3 = ((unsigned long *)*a1)[1];
  v4 = *(unsigned long *)a1[1];
  v5 = *(unsigned long *)&a1[1][8];
  *a0 = *(unsigned long *)*a1;
  a0[1] = v3;
  a0[2] = v4;
  a0[3] = v5;
  v3 = *(unsigned long *)a1[2];
  v4 = *(unsigned long *)&a1[2][8];
  v5 = *(unsigned long *)a1[3];
  v6 = *(unsigned long *)&a1[3][8];
  v7 = *(unsigned long *)&a1[4][8];
  v8 = *(unsigned long *)a1[5];
  v9 = *(unsigned long *)&a1[5][8];
  a0[8] = *(unsigned long *)a1[4];
  a0[9] = v7;
  a0[10] = v8;
  a0[0xb] = v9;
  a0[4] = v3;
  a0[5] = v4;
  a0[6] = v5;
  a0[7] = v6;
  v3 = *(unsigned long *)a1[6];
  v4 = *(unsigned long *)&a1[6][8];
  v5 = *(unsigned long *)a1[7];
  v6 = *(unsigned long *)&a1[7][8];
  v7 = *(unsigned long *)&a1[8][8];
  v8 = *(unsigned long *)a1[9];
  v9 = *(unsigned long *)&a1[9][8];
  a0[0x10] = *(unsigned long *)a1[8];
  a0[0x11] = v7;
  a0[0x12] = v8;
  a0[0x13] = v9;
  a0[0xc] = v3;
  a0[0xd] = v4;
  a0[0xe] = v5;
  a0[0xf] = v6;
  v3 = *(unsigned long *)a1[10];
  v4 = *(unsigned long *)&a1[10][8];
  v5 = *(unsigned long *)a1[0xb];
  v6 = *(unsigned long *)&a1[0xb][8];
  v7 = *(unsigned long *)a1[0xc];
  v8 = *(unsigned long *)&a1[0xc][8];
  a0[0x1a] = *(unsigned long *)a1[0xd];
  a0[0x16] = v5;
  a0[0x17] = v6;
  a0[0x18] = v7;
  a0[0x19] = v8;
  a0[0x14] = v3;
  a0[0x15] = v4;
  return;
}
