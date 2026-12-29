// Entry: 141a25e20
// Requested addresses: 141a25e20
// Status: ok

void FUN_141a25e20(longlong param_1,char param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined1 uVar4;
  undefined8 uVar5;
  longlong lVar6;
  char acStackX_10 [8];
  undefined1 auStackX_18 [8];
  undefined1 auStackX_20 [8];
  undefined1 auStack_38 [8];
  undefined1 auStack_30 [8];
  longlong *plStack_28;
  
  FUN_141c89bc0(auStack_30);
  if ((param_2 != '\0') && (param_2 != '\x01')) {
    if ((param_2 != '\x02') && (param_2 != '\x05')) goto LAB_141a25f77;
  }
  uVar5 = func_0x0001414e1470(param_1);
  auStackX_18[0] = FUN_1414d42e0(uVar5,auStack_30);
  acStackX_10[0] = '\0';
  uVar4 = FUN_141a06350(param_1,auStackX_18,acStackX_10);
  auStackX_18[0] = uVar4;
  lVar6 = func_0x0001414e1470(param_1);
  if (*(longlong *)(lVar6 + 0x28) == -1) {
    if (*(char *)(param_1 + 0x349) != '\0') {
      *(undefined1 *)(param_1 + 0x349) = 0;
      auStackX_20[0] = 0;
      auStackX_20[0] = FUN_141a061f0(param_1,auStackX_20);
      FUN_141b82220(param_1,auStackX_20[0],0);
    }
    FUN_141b14180(*(undefined8 *)(param_1 + 0x2c0),0);
    FUN_1415afe00(*(undefined8 *)(param_1 + 0x2c0),0);
    *(undefined1 *)(*(longlong *)(param_1 + 0x2c0) + 0x301) = 1;
    auStack_38[0] = 0;
    FUN_141a34370(param_1,auStack_38,1);
    uVar5 = 4;
    if (acStackX_10[0] != '\0') {
      uVar5 = 1;
    }
    (**(code **)(**(longlong **)(param_1 + 0x310) + 0x280))(*(longlong **)(param_1 + 0x310),uVar5);
    FUN_141a3b130(param_1,uVar4,1);
  }
  else {
    FUN_141a06710(param_1,param_2,uVar4);
    uVar5 = 4;
    if (acStackX_10[0] != '\0') {
      uVar5 = 1;
    }
    (**(code **)(**(longlong **)(param_1 + 0x310) + 0x280))(*(longlong **)(param_1 + 0x310),uVar5);
  }
LAB_141a25f77:
  FUN_141a3e830(param_1);
  if (plStack_28 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_28 + 1;
    lVar6 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plStack_28)(plStack_28);
      LOCK();
      piVar2 = (int *)((longlong)plStack_28 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plStack_28 + 8))(plStack_28,1);
      }
    }
  }
  return;
}


