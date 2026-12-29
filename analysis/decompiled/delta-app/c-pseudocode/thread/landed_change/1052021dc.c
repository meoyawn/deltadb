// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::landed_change::LandResultDecoder>::finish
// Address: 0x1052021dc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCsd3o7nXBhynO_6thread13landed_changeNtB5_17LandResultDecoder6finish(long *a0,struct_101 *a1)
{
  unsigned long *v1; // tmp
  long v2; // stack - 0xb8 | x22
  long v3; // d0 | stack - 0xc8 | x8
  char v4 [16]; // b0 | d0 | h0 | q0 | s0 | stack - 0x90
  char v5 [16]; // b1 | d1 | h1 | q1 | s1 | stack - 0x80
  long v6; // q0 | stack - 0xc0 | x8
  long v7; // stack - 0xb8 | x22 | x8
  long v8; // d0 | stack - 0xb0
  long v9; // q0 | stack - 0xa8
  long v10; // d1 | stack - 0xa0
  long v11; // q1 | stack - 0x98
  long v12; // d0 | stack - 0x70
  long v13; // q0 | stack - 0x68
  long v14; // d1 | stack - 0x60
  long v15; // q1 | stack - 0x58
  long v16; // d0 | stack - 0x50
  long v17; // q0 | stack - 0x48
  long v18; // d1 | stack - 0x40
  long v19; // q1 | stack - 0x38
  
  v3 = 0;
  v6 = 8;
  v7 = 0;
  __RNvMs0_NtCsd3o7nXBhynO_6thread13landed_changeNtB5_17LandResultDecoder5drain(a1,1,&v3);
  if (((unsigned char *)&a1->field_0xc2)[1] & 1) {
    v2 = v7;
    if (v7 == v3)
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsd3o7nXBhynO_6thread13landed_change15LandResultChunkE8grow_oneBQ_(&v3);
    v1 = (unsigned long *)(v6 + v2 * 0xd0);
    *v1 = dat_10774e6b0;
    v1[1] = dat_10774e6b8;
    v7 = v2 + 1;
  }
  v12 = a1->field_0x70;
  v13 = a1->field_0x78;
  v14 = a1->field_0x80;
  v15 = a1->field_0x88;
  v16 = a1->field_0x90;
  v17 = a1->field_0x98;
  v18 = a1->field_0xa0;
  v19 = a1->field_0xa8;
  v8 = a1->field_0x30;
  v9 = a1->field_0x38;
  v10 = a1->field_0x40;
  v11 = a1->field_0x48;
  v4[0] = a1->field_0x50[0];
  v4[1] = a1->field_0x50[1];
  v4[2] = a1->field_0x50[2];
  v4[3] = a1->field_0x50[3];
  v4[4] = a1->field_0x50[4];
  v4[5] = a1->field_0x50[5];
  v4[6] = a1->field_0x50[6];
  v4[7] = a1->field_0x50[7];
  *(unsigned long *)&v4[8] = a1->field_0x58;
  v5[0] = a1->field_0x60[0];
  v5[1] = a1->field_0x60[1];
  v5[2] = a1->field_0x60[2];
  v5[3] = a1->field_0x60[3];
  v5[4] = a1->field_0x60[4];
  v5[5] = a1->field_0x60[5];
  v5[6] = a1->field_0x60[6];
  v5[7] = a1->field_0x60[7];
  *(unsigned long *)&v5[8] = a1->field_0x68;
  *(char *)&a1->field_0x30 = 0xff;
  if (a1->field_0x0)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x8,a1->field_0x0,1);
  if (a1->field_0x18)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a1->field_0x20,a1->field_0x18,1);
  a1->field_0x0 = 0;
  a1->field_0x8 = 1;
  a1->field_0x10 = 0;
  a1->field_0x18 = 0;
  a1->field_0x20 = 1;
  a1->field_0x28 = 0;
  a1->field_0x70 = v12;
  a1->field_0x78 = v13;
  a1->field_0x80 = v14;
  a1->field_0x88 = v15;
  a1->field_0x90 = v16;
  a1->field_0x98 = v17;
  a1->field_0xa0 = v18;
  a1->field_0xa8 = v19;
  a1->field_0x30 = v8;
  a1->field_0x38 = v9;
  a1->field_0x40 = v10;
  a1->field_0x48 = v11;
  *(unsigned long *)a1->field_0x50 = *(unsigned long *)v4;
  a1->field_0x58 = *(unsigned long *)&v4[8];
  *(unsigned long *)a1->field_0x60 = *(unsigned long *)v5;
  a1->field_0x68 = *(unsigned long *)&v5[8];
  a1->field_0xc2 = 0;
  a1->field_0xb0 = 0;
  a1->field_0xb8 = 0;
  a1->field_0xc0 = 0;
  *a0 = v3;
  a0[1] = v6;
  a0[2] = v7;
  return;
}
