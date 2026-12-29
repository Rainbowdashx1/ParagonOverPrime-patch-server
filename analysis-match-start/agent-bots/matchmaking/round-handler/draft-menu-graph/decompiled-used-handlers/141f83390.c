// Entry: 141f83390
// Requested addresses: 141f83390
// Status: ok

void FUN_141f83390(undefined8 param_1,longlong param_2,longlong *param_3)

{
  byte bVar1;
  longlong *plVar2;
  char cVar3;
  uint uVar4;
  longlong lVar5;
  longlong lVar6;
  longlong lStackX_10;
  
  plVar2 = *(longlong **)(param_2 + 0x20);
  lVar5 = *plVar2;
  *(longlong **)(param_2 + 0x20) = plVar2 + 1;
  lStackX_10 = 0;
  bVar1 = *(byte *)(plVar2 + 1);
  *(longlong *)(param_2 + 0x20) = (longlong)plVar2 + 9;
  (**(code **)((ulonglong)bVar1 * 8 + 0x146194490))
            (*(undefined8 *)(param_2 + 0x18),param_2,&lStackX_10);
  *param_3 = 0;
  if (lVar5 != 0) {
    uVar4 = *(uint *)(lVar5 + 0xcc) >> 0xe;
    if (lStackX_10 == 0) {
      if ((uVar4 & 1) != 0) {
        param_3[1] = 0;
        return;
      }
    }
    else if ((uVar4 & 1) == 0) {
      if (*(int *)(lVar5 + 0x38) <= *(int *)(*(longlong *)(lStackX_10 + 0x10) + 0x38)) {
        lVar6 = 0;
        if (*(longlong *)
             (*(longlong *)(*(longlong *)(lStackX_10 + 0x10) + 0x30) +
             (longlong)*(int *)(lVar5 + 0x38) * 8) == lVar5 + 0x30) {
          lVar6 = lStackX_10;
        }
        *param_3 = lVar6;
      }
    }
    else {
      cVar3 = FUN_141e11da0(*(undefined8 *)(lStackX_10 + 0x10),lVar5);
      if (cVar3 != '\0') {
        *param_3 = lStackX_10;
        if (lStackX_10 == 0) {
          param_3[1] = 0;
        }
        lVar5 = FUN_141f6f930(lStackX_10,lVar5);
        param_3[1] = lVar5;
        return;
      }
    }
  }
  return;
}


