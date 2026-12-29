// Entry: 141f840f0
// Requested addresses: 141f840f0
// Status: ok

void FUN_141f840f0(undefined8 param_1,longlong param_2)

{
  longlong lVar1;
  longlong lVar2;
  longlong lVar3;
  byte bVar4;
  longlong lVar5;
  char acStackX_10 [8];
  
  *(undefined8 *)(param_2 + 0x38) = 0;
  *(undefined8 *)(param_2 + 0x30) = 0;
  bVar4 = **(byte **)(param_2 + 0x20);
  *(byte **)(param_2 + 0x20) = *(byte **)(param_2 + 0x20) + 1;
  (**(code **)((ulonglong)bVar4 * 8 + 0x146194490))(*(undefined8 *)(param_2 + 0x18),param_2,0);
  lVar5 = *(longlong *)(param_2 + 0x30);
  lVar1 = *(longlong *)(param_2 + 0x38);
  if ((lVar5 == 0) || (lVar2 = FUN_141f59020(), *(longlong *)(lVar5 + 8) != lVar2)) {
    lVar5 = 0;
    lVar2 = *(longlong *)(param_2 + 0x30);
    if (((lVar2 != 0) && (lVar3 = FUN_141f58f70(), *(longlong *)(lVar2 + 8) == lVar3)) &&
       ((lVar5 = *(longlong *)(lVar2 + 0x78), lVar5 == 0 ||
        (lVar2 = FUN_141f59020(), *(longlong *)(lVar5 + 8) != lVar2)))) {
      lVar5 = 0;
    }
  }
  acStackX_10[0] = '\0';
  bVar4 = **(byte **)(param_2 + 0x20);
  *(byte **)(param_2 + 0x20) = *(byte **)(param_2 + 0x20) + 1;
  (**(code **)((ulonglong)bVar4 * 8 + 0x146194490))
            (*(undefined8 *)(param_2 + 0x18),param_2,acStackX_10);
  if (lVar1 != 0) {
    if (acStackX_10[0] == '\0') {
      bVar4 = 0;
    }
    else {
      bVar4 = *(byte *)(lVar5 + 0x7a);
    }
    *(byte *)((ulonglong)*(byte *)(lVar5 + 0x79) + lVar1) =
         ~*(byte *)(lVar5 + 0x7b) & *(byte *)((ulonglong)*(byte *)(lVar5 + 0x79) + lVar1) | bVar4;
  }
  return;
}


