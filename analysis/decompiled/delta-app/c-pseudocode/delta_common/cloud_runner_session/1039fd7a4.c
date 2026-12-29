// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::cloud_runner_session::CloudRunnerSession>::new
// Address: 0x1039fd7a4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs1_NtCs5yj3heXl1W2_12delta_common20cloud_runner_sessionNtB5_18CloudRunnerSession3new(struct_51 *a0,void *a1,unsigned long a2,unsigned long a3)
{
  unsigned long v1; // stack - 0x110 | x23
  long v2; // x8
  long *v3; // stack - 0x108 | x24
  unsigned long v4; // d0 | stack - 0x100 | stack - 0x130
  unsigned long v5; // q0 | stack - 0x128 | stack - 0xf8
  unsigned long v6; // stack - 0x120 | stack - 0xf0 | x8
  char v7 [16]; // q1 | stack - 0xa0 | stack - 0xe8
  char v8 [16]; // q0 | stack - 0x90 | stack - 0xd8
  unsigned long v9; // d0 | d1 | stack - 0x80 | stack - 0xc8
  unsigned long v10; // q0 | q1 | stack - 0x78 | stack - 0xc0
  char v11 [16]; // q2 | stack - 0x70 | stack - 0xb8
  unsigned long v12; // stack - 0x60 | stack - 0xa8 | x8
  char v13 [16]; // d1 | q1 | stack - 0xa0 | stack - 0xe8
  char v14 [16]; // d0 | q0 | stack - 0x90 | stack - 0xd8
  unsigned long v15; // d0 | d1 | stack - 0x80 | stack - 0xc8
  unsigned long v16; // q0 | q1 | stack - 0x78 | stack - 0xc0
  char v17 [16]; // d1 | q1 | q2 | stack - 0x70 | stack - 0xb8
  unsigned long v18; // stack - 0x60 | stack - 0xa8 | x8
  
  __RNvMs2_NtCselsIFnXOfRf_12delta_remote14runner_sessionNtB5_13RunnerSession3new(&v1);
  v15 = v9;
  v16 = v10;
  memcpy(&v17,&v11,0x10);
  v18 = v12;
  memcpy(&v13,&v7,0x10);
  memcpy(&v14,&v8,0x10);
  v2 = *v3;
  *v3 = v2 + 1;
  if (v2 != -1) {
    *(unsigned long *)v17 = SUB168(*(unsigned __int128 *)v11,0);
    *(unsigned long *)&v17[8] = SUB168(*(unsigned __int128 *)v11,8);
    a0->field_0x50 = v9;
    a0->field_0x58 = v10;
    a0->field_0x60 = *(unsigned long *)v17;
    a0->field_0x68 = *(unsigned long *)&v17[8];
    a0->field_0x70 = v12;
    *(unsigned long *)v13 = SUB168(*(unsigned __int128 *)v7,0);
    *(unsigned long *)&v13[8] = SUB168(*(unsigned __int128 *)v7,8);
    *(unsigned long *)v14 = SUB168(*(unsigned __int128 *)v8,0);
    *(unsigned long *)&v14[8] = SUB168(*(unsigned __int128 *)v8,8);
    a0->field_0x30 = *(unsigned long *)v13;
    a0->field_0x38 = *(unsigned long *)&v13[8];
    a0->field_0x40 = *(unsigned long *)v14;
    a0->field_0x48 = *(unsigned long *)&v14[8];
    memcpy(&a0->field_0x1f8[8],a1,0x1420);
    a0->field_0x0 = 0;
    a0->field_0x8 = 0;
    a0->field_0x1620 = a2;
    a0->field_0x1628 = a3;
    a0->field_0x20 = 3;
    a0->field_0x28 = 0;
    a0->field_0x1f0 = v3;
    a0->field_0x1630 = v1;
    a0->field_0x1638 = v3;
    a0->field_0x1640 = v4;
    a0->field_0x1648 = v5;
    a0->field_0x1650 = v6;
    a0->field_0x1658 = 0;
    return;
  }
  (*(void *)SoftwareBreakpoint(1,0x1039fd898))(); // jump-as-call
  return;
}
