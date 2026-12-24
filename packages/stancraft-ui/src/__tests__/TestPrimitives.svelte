<!-- File: packages/stancraft-ui/src/__tests__/TestPrimitives.svelte -->
<script lang="ts">
  import { Badge, Button, Card, Input, Kbd, Modal } from "../index";

  let {
    buttonDisabled = false,
    onButtonClick,
    modalOpen = true,
    onModalClose,
  }: {
    buttonDisabled?: boolean;
    onButtonClick: () => void;
    modalOpen?: boolean;
    onModalClose: () => void;
  } = $props();

  let searchVal = $state("");
</script>

<Card>
  <Badge tone="ok">Running</Badge>
  <Button variant="primary" disabled={buttonDisabled} onclick={onButtonClick}>Launch</Button>
  <Input aria-label="Search" bind:value={searchVal} />
  <Kbd>Ctrl+K</Kbd>
  <Modal open={modalOpen} title="Add App" onclose={onModalClose}>
    <div>Modal Body</div>
  </Modal>
</Card>
