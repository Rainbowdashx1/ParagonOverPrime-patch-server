// Entry: 14178f2c0
// Requested addresses: 14178f2c0
// Status: ok

longlong * FUN_14178f2c0(longlong param_1,longlong *param_2)

{
  if (*(longlong *)(param_1 + 0x5d4) == 0) {
    FUN_14152fe20(param_2,param_1,*(undefined8 *)(param_1 + 0x5cc));
    return param_2;
  }
  *param_2 = *(longlong *)(param_1 + 0x5d4);
  return param_2;
}


