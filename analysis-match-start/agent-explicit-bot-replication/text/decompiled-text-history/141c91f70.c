// Requested: 141c91f70
// Entry: 141c91f70
// End: 141c91fbb
// Status: ok

undefined8 * FUN_141c91f70(undefined8 *param_1,ulonglong param_2)

{
  *param_1 = &UNK_144ef29b0;
  FUN_141c8c900(param_1 + 1);
  *param_1 = &UNK_144ef0e58;
  if ((param_2 & 1) != 0) {
    FUN_141a008b0(param_1,0x28);
  }
  return param_1;
}

