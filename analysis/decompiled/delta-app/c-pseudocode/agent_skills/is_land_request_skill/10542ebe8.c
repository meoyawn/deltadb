// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::is_land_request_skill
// Address: 0x10542ebe8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

bool __RNvCswNYa5su7Pa_12agent_skills21is_land_request_skill(void *a0) // return-dupe
{
  long *v1; // x8
  
  v1 = ((long **)a0)[6];
  if (((long *)a0)[7] != 0x11) { // branch-flip
    if (((long *)a0)[7] != 0xb)
      return 0;
    if (*v1 != 0x6c2d70752d746573 || *(long *)((long)v1 + 3) != 0x646e616c2d70752d)
      return 0;
  }
  else if ((*v1 != 0x6c2d65736f6f6863 || v1[1] != 0x6c696b732d646e61) || *(char *)&v1[2] != 'l')
    return 0;
  return ((long *)a0)[0x11] == -0x8000000000000000;
}
