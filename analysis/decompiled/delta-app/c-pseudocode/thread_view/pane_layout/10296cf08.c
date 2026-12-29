// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::pane_layout::clamp_dragged_prose_width
// Address: 0x10296cf08; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

int __RNvNtCs8IpwkmZUuEM_11thread_view11pane_layout25clamp_dragged_prose_width(int a0,char a1[16],float a2)
{
  unsigned int v1; // d3 | s1 | s3 | w8
  unsigned int v2; // s0 | s1
  unsigned int v3; // d1 | s0
  int v4; // s0
  unsigned long v5; // d0
  unsigned int v6; // d0
  unsigned char v7; // d1
  unsigned char v8; // d1
  unsigned char v9; // d1
  
  v9 = (unsigned int)a0 >> 0x18;
  v8 = (unsigned int)a0 >> 0x10;
  v7 = (unsigned int)a0 >> 8;
  a2 = a2 * 28.0;
  v1 = ((union { float from; unsigned int to; }){ .from = a2 }).to ^ (unsigned int)(((union { float from; int to; }){ .from = a2 }).to >> 0x1f) >> 1;
  v2 = -(unsigned int)((char)SUB161(*(unsigned __int128 *)a1,3) < '\0');
  v6 = -(unsigned int)(a0 < 0);
  v3 = v2 >> 1;
  v4 = CONCAT13((unsigned char)(v2 >> 0x19) ^ SUB161(*(unsigned __int128 *)a1,3),CONCAT12((unsigned char)(v3 >> 0x10) ^ SUB161(*(unsigned __int128 *)a1,2),CONCAT11((unsigned char)(v3 >> 8) ^ SUB161(*(unsigned __int128 *)a1,1),(unsigned char)v3 ^ SUB161(*(unsigned __int128 *)a1,0))));
  v5 = CONCAT44(a2,a2) ^ (CONCAT44(a2,a2) ^ CONCAT17(v9,CONCAT16(v8,CONCAT15(v7,CONCAT14((unsigned char)a0,SUB164(*(unsigned __int128 *)a1,0)))))) & CONCAT44(-(unsigned int)((int)v1 < (int)(CONCAT17((unsigned char)(v6 >> 0x19) ^ v9,CONCAT16((unsigned char)((undefined3)(v6 >> 9) >> 8) ^ v8,CONCAT15((unsigned char)((v6 >> 1) >> 8) ^ v7,CONCAT14((unsigned char)(v6 >> 1) ^ (unsigned char)a0,v4)))) >> 0x20)),-(unsigned int)((int)v1 < v4));
  v1 = -(unsigned int)((int)v5 < 0);
  v2 = v1 >> 1;
  v3 = -(unsigned int)((long)v5 < 0) >> 1;
  v4 = v5;
  if (CONCAT13((unsigned char)(-(unsigned int)((long)v5 < 0) >> 0x19) ^ (unsigned char)(v5 >> 0x38),CONCAT12((unsigned char)(v3 >> 0x10) ^ (unsigned char)(v5 >> 0x30),CONCAT11((unsigned char)(v3 >> 8) ^ (unsigned char)(v5 >> 0x28),(unsigned char)v3 ^ (unsigned char)(v5 >> 0x20)))) <= CONCAT13((unsigned char)(v1 >> 0x19) ^ (unsigned char)(v5 >> 0x18),CONCAT12((unsigned char)(v2 >> 0x10) ^ (unsigned char)(v5 >> 0x10),CONCAT11((unsigned char)(v2 >> 8) ^ (unsigned char)(v5 >> 8),(unsigned char)v2 ^ (unsigned char)v5))))
    v4 = v5 >> 0x20;
  return v4;
}
