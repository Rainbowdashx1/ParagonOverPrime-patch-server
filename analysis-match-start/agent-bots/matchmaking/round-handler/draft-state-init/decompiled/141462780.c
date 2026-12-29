// Entry: 141462780
// Requested addresses: 141462780
// Status: ok

void FUN_141462780(longlong param_1,int param_2,int param_3)

{
  longlong *plVar1;
  longlong lVar2;
  int iVar3;
  int iVar4;
  longlong *plVar5;
  undefined8 *puVar6;
  int iVar7;
  longlong lVar8;
  longlong lStack_48;
  int iStack_40;
  int iStack_3c;
  
  lVar8 = 0;
  lStack_48 = 0;
  iStack_40 = 0;
  iStack_3c = 0;
  iVar7 = 0;
  iVar3 = 0;
joined_r0x0001414627b8:
  do {
    if (param_2 < 1) {
      iVar7 = *(int *)(param_1 + 0x20);
      *(int *)(param_1 + 0x20) = iVar7 + 1;
      if (*(int *)(param_1 + 0x24) < iVar7 + 1) {
        FUN_140813630(param_1 + 0x18,iVar7);
      }
      puVar6 = (undefined8 *)((longlong)iVar7 * 0x10 + *(longlong *)(param_1 + 0x18));
      *puVar6 = 0;
      *(int *)(puVar6 + 1) = iVar3;
      if (iVar3 == 0) {
        *(undefined4 *)((longlong)puVar6 + 0xc) = 0;
      }
      else {
        FUN_140863300(puVar6,iVar3,0);
        func_0x0001443f7454(*puVar6,lVar8,(longlong)iVar3 << 3);
      }
      if (lVar8 != 0) {
        FUN_141ca4720(lVar8);
      }
      return;
    }
    param_2 = param_2 + -1;
    if (param_3 != 1) goto LAB_1414627d4;
  } while (*(int *)(param_1 + 0x38) < 1);
  plVar5 = (longlong *)(param_1 + 0x30);
  goto LAB_1414627de;
LAB_1414627d4:
  if (0 < *(int *)(param_1 + 0x48)) {
    plVar5 = (longlong *)(param_1 + 0x40);
LAB_1414627de:
    iVar4 = (int)plVar5[1];
    plVar1 = (longlong *)*plVar5;
    lVar2 = *plVar1;
    if (iVar4 + -1 != 0) {
      func_0x0001443f745a(plVar1,plVar1 + 1,(longlong)(iVar4 + -1) << 3);
      iVar4 = (int)plVar5[1];
    }
    *(int *)(plVar5 + 1) = iVar4 + -1;
    FUN_140864420(plVar5);
    if (lVar2 != 0) {
      iStack_40 = iVar3 + 1;
      if (iVar7 < iStack_40) {
        FUN_1408133f0(&lStack_48,iVar3);
        lVar8 = lStack_48;
        iVar7 = iStack_3c;
      }
      *(longlong *)(lVar8 + (longlong)iVar3 * 8) = lVar2;
      iVar3 = iStack_40;
    }
  }
  goto joined_r0x0001414627b8;
}


