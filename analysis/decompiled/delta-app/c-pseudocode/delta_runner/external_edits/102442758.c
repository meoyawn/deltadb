// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::external_edits::ExternalEditsReporter>::new
// Address: 0x102442758; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs9gzNNEMJy83_12delta_runner14external_editsNtB2_21ExternalEditsReporter3new(void *a0,void *a1,unsigned long a2)
{
  char v1 [16]; // q0 | stack - 0x58 | stack - 0x60 | stack - 0xb8
  char v2 [16]; // q1 | stack - 0x48 | stack - 0x50 | stack - 0xa8
  char v3 [1208]; // stack - 0x14f8
  unsigned long v4; // stack - 0x1040
  unsigned long v5; // d0 | stack - 0x80 | stack - 0xd8
  unsigned long v6; // q0 | stack - 0x78 | stack - 0xd0
  unsigned long v7; // d1 | stack - 0x70 | stack - 0xc8
  unsigned long v8; // q1 | stack - 0x68 | stack - 0xc0
  char v9; // stack - 0x98
  unsigned long v10; // stack - 0x90 | x1 | x19
  unsigned long v11; // stack - 0x88
  unsigned long v12; // d0 | ram 0x109625290 | stack - 0x80
  unsigned long v13; // q0 | ram 0x109625298 | stack - 0x78
  unsigned long v14; // d1 | ram 0x1096252a0 | stack - 0x70
  unsigned long v15; // q1 | ram 0x1096252a8 | stack - 0x68
  unsigned long v16; // d0 | ram 0x109625290 | stack - 0x60
  unsigned long v17; // q0 | ram 0x109625298 | stack - 0x58
  unsigned long v18; // d1 | ram 0x1096252a0 | stack - 0x50
  unsigned long v19; // q1 | ram 0x1096252a8 | stack - 0x48
  
  v4 = 0;
  v12 = dat_109625290;
  v13 = dat_109625298;
  v14 = dat_1096252a0;
  v15 = dat_1096252a8;
  v16 = dat_109625290;
  v17 = dat_109625298;
  v18 = dat_1096252a0;
  v19 = dat_1096252a8;
  memcpy(v3,a1,0x1420);
  v5 = v12;
  v6 = v13;
  v7 = v14;
  v8 = v15;
  *(unsigned long *)&v1[8] = v17;
  *(unsigned long *)v1 = v16;
  *(unsigned long *)&v2[8] = v19;
  *(unsigned long *)v2 = v18;
  v9 = 0;
  v11 = 0;
  v10 = a2;
  __RNvMNtCs9gzNNEMJy83_12delta_runner14external_editsNtB2_21ExternalEditsReporter28seed_external_edit_fallbacks(v3);
  memcpy(a0,v3,0x1478);
  return;
}
