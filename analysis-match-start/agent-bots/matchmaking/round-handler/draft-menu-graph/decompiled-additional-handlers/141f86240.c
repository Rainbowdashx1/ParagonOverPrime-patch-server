// Entry: 141f86240
// Requested addresses: 141f86240
// Status: ok

void FUN_141f86240(undefined8 param_1,longlong param_2,longlong param_3)

{
  byte bVar1;
  int iVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  int iVar6;
  
  lVar4 = **(longlong **)(param_2 + 0x20);
  *(longlong *)(param_2 + 0x20) = (longlong)*(longlong **)(param_2 + 0x20) + 0xc;
  for (lVar5 = *(longlong *)(lVar4 + 0x70); lVar5 != 0; lVar5 = *(longlong *)(lVar5 + 0x58)) {
    if ((((*(ulonglong *)(lVar5 + 0x40) >> 0xd & 1) == 0) &&
        ((*(ulonglong *)(lVar5 + 0x40) >> 0x23 & 1) == 0)) &&
       (iVar6 = 0, 0 < *(int *)(lVar5 + 0x38))) {
      do {
        iVar2 = *(int *)(lVar5 + 0x4c);
        iVar3 = *(int *)(lVar5 + 0x3c);
        bVar1 = **(byte **)(param_2 + 0x20);
        *(byte **)(param_2 + 0x20) = *(byte **)(param_2 + 0x20) + 1;
        (**(code **)((ulonglong)bVar1 * 8 + 0x146194490))
                  (*(undefined8 *)(param_2 + 0x18),param_2,(longlong)iVar2 + iVar6 * iVar3 + param_3
                  );
        iVar6 = iVar6 + 1;
      } while (iVar6 < *(int *)(lVar5 + 0x38));
    }
  }
  if ((*(uint *)(lVar4 + 0xb0) & 0x200000) != 0) {
    (**(code **)(**(longlong **)(lVar4 + 0xb8) + 0x98))(*(longlong **)(lVar4 + 0xb8),param_3);
  }
  *(ulonglong *)(param_2 + 0x20) =
       (ulonglong)(*(longlong *)(param_2 + 0x20) != 0) + *(longlong *)(param_2 + 0x20);
  return;
}


