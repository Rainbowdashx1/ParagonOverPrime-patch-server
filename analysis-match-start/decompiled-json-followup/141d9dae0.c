// Entry: 141d9dae0
// Requested addresses: 141d9dae0
// Status: ok

undefined8 FUN_141d9dae0(undefined8 param_1,undefined8 param_2,undefined8 param_3)

{
  longlong *plVar1;
  int *piVar2;
  char cVar3;
  undefined8 uVar4;
  longlong *plStack_18;
  longlong *plStack_10;
  
  FUN_141171790(param_1,&plStack_18,param_2);
  if (plStack_18 != (longlong *)0x0) {
    cVar3 = (**(code **)(*plStack_18 + 0x60))(plStack_18,param_3);
    if (cVar3 != '\0') {
      uVar4 = 1;
      goto LAB_141d9db19;
    }
  }
  uVar4 = 0;
LAB_141d9db19:
  if (plStack_10 != (longlong *)0x0) {
    plVar1 = plStack_10 + 1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    if ((int)*plVar1 == 0) {
      (**(code **)*plStack_10)(plStack_10);
      piVar2 = (int *)((longlong)plStack_10 + 0xc);
      *piVar2 = *piVar2 + -1;
      if (*piVar2 == 0) {
        (**(code **)(*plStack_10 + 8))(plStack_10,1);
      }
    }
  }
  return uVar4;
}


