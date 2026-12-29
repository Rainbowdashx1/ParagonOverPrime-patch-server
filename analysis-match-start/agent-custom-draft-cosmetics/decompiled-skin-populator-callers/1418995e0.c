// Function: FUN_1418995e0
// Entry: 1418995e0
// Status: ok

void FUN_1418995e0(longlong param_1,undefined8 param_2)

{
  undefined8 auStackX_8 [4];
  
  *(undefined8 *)(param_1 + 0x2b8) = param_2;
  FUN_1418745e0();
  FUN_1415b25f0(*(undefined8 *)(param_1 + 0x2a8),*(undefined1 *)(param_1 + 0x2c8));
  FUN_1415b2b70(*(undefined8 *)(param_1 + 0x2a8),0);
  if (0 < *(int *)(param_1 + 0x2c8)) {
    auStackX_8[0] = **(undefined8 **)(param_1 + 0x2c0);
    FUN_140be68a0(param_1 + 0x2d8,auStackX_8);
  }
  return;
}


