// Requested: 14360fda0
// Entry: 14360fda0
// End: 14360fdc7
// Status: ok

void FUN_14360fda0(longlong param_1,longlong param_2)

{
  longlong alStackX_10 [3];
  
  if ((*(byte *)(param_2 + 0x22a) & 0x20) == 0) {
    alStackX_10[0] = param_2;
    FUN_140ae56b0(param_1 + 0x238,alStackX_10);
  }
  return;
}

