// Requested: 1438ae540
// Entry: 1438ae540
// End: 1438ae585
// Status: ok

void FUN_1438ae540(longlong *param_1)

{
  longlong *plVar1;
  longlong lVar2;
  longlong lVar3;
  longlong lVar4;
  byte bVar5;
  float fVar6;
  
  func_0x0001433a1600();
  lVar2 = (**(code **)(*param_1 + 0x160))(param_1);
  plVar1 = *(longlong **)(lVar2 + 0x120);
  if (plVar1 != (longlong *)0x0) {
    (**(code **)(*plVar1 + 0x688))(plVar1,param_1);
  }
  if (*(byte *)(param_1 + 0x1e) < 3) {
    return;
  }
  lVar2 = param_1[0x1c];
  if (lVar2 != 0) {
    lVar3 = FUN_143ac8490();
    if ((*(int *)(lVar3 + 0x38) <= *(int *)(*(longlong *)(lVar2 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar2 + 0x10) + 0x30) + (longlong)*(int *)(lVar3 + 0x38) * 8)
        == lVar3 + 0x30)) {
      lVar3 = FUN_143ba6280();
      if ((*(int *)(*(longlong *)(lVar2 + 0x10) + 0x38) < *(int *)(lVar3 + 0x38)) ||
         (lVar4 = lVar2,
         *(longlong *)
          (*(longlong *)(*(longlong *)(lVar2 + 0x10) + 0x30) + (longlong)*(int *)(lVar3 + 0x38) * 8)
         != lVar3 + 0x30)) {
        lVar4 = 0;
      }
      *(byte *)((longlong)param_1 + 0x22a) = *(byte *)((longlong)param_1 + 0x22a) & 0xf7;
      bVar5 = 0;
      if (lVar4 == 0) {
        bVar5 = 8;
      }
      *(byte *)((longlong)param_1 + 0x22a) = *(byte *)((longlong)param_1 + 0x22a) | bVar5;
      goto LAB_1438ae604;
    }
  }
  lVar2 = 0;
LAB_1438ae604:
  if (plVar1 != (longlong *)0x0) {
    fVar6 = (float)(**(code **)(*plVar1 + 0x660))(plVar1,lVar2);
    *(int *)((longlong)param_1 + 0x22c) = (int)fVar6;
  }
  return;
}

