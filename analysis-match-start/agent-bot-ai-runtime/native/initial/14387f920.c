// Requested: 14387f920
// Entry: 14387f920
// End: 14387f9e1
// Status: ok

void FUN_14387f920(longlong *param_1,longlong param_2)

{
  longlong *plVar1;
  longlong lStack_28;
  undefined4 uStack_20;
  longlong lStack_18;
  undefined4 uStack_10;
  
  if (param_2 == 0) {
    plVar1 = (longlong *)param_1[0x57];
    if (plVar1 == (longlong *)0x0) {
      uStack_20 = (int)param_1[0xac];
      plVar1 = &lStack_28;
      lStack_28 = param_1[0xab];
    }
    else {
      plVar1 = (longlong *)(**(code **)(*plVar1 + 0x718))(plVar1,&lStack_28);
    }
    lStack_18 = *plVar1;
    uStack_10 = (undefined4)plVar1[1];
    (**(code **)(*param_1 + 0xd98))(param_1,&lStack_18);
    if ((char)param_1[0x59] != '\0') {
      (**(code **)(*param_1 + 0xd40))(param_1,param_1);
    }
  }
  FUN_1435937d0(param_1,param_2);
  plVar1 = (longlong *)param_1[0x4a];
  if ((plVar1 != (longlong *)0x0) && (((byte)param_1[0x7a] & 6) == 6)) {
    (**(code **)(*plVar1 + 0x308))(plVar1,1);
  }
  return;
}

