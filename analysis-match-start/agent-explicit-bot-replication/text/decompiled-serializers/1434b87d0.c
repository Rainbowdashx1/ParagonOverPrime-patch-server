// Requested: 1434b87d0
// Entry: 1434b87d0
// End: 1434b88a8
// Status: ok

undefined8 * FUN_1434b87d0(undefined8 *param_1)

{
  undefined8 uVar1;
  
  FUN_141f63f90();
  *param_1 = &UNK_14536b268;
  param_1[5] = &UNK_14536b670;
  func_0x0001439e6bf0(param_1 + 6);
  param_1[6] = &UNK_14536b220;
  param_1[0xc] = 0;
  param_1[0xd] = 0;
  param_1[0xe] = 0;
  param_1[0xf] = 0;
  *(undefined2 *)((longlong)param_1 + 0x8d) = 0;
  param_1[0x12] = 0;
  param_1[0x13] = 0;
  uVar1 = FUN_143a80810();
  uVar1 = func_0x000141f707e0(param_1,uVar1);
  param_1[0x14] = uVar1;
  *(undefined1 *)(param_1 + 7) = 2;
  *(byte *)((longlong)param_1 + 0x3a) = *(byte *)((longlong)param_1 + 0x3a) & 0xfd | 4;
  FUN_1439f95a0(param_1 + 6,0);
  *(byte *)((longlong)param_1 + 0x89) = *(byte *)((longlong)param_1 + 0x89) | 6;
  *(byte *)(param_1 + 0x11) = *(byte *)(param_1 + 0x11) & 0xf7;
  *(byte *)((longlong)param_1 + 0x8b) = *(byte *)((longlong)param_1 + 0x8b) & 0xbf;
  *(byte *)((longlong)param_1 + 0x8a) = *(byte *)((longlong)param_1 + 0x8a) & 0xf3 | 2;
  param_1[0x10] = 0xffffffffffffffff;
  *(undefined1 *)((longlong)param_1 + 0x8c) = 0;
  return param_1;
}

