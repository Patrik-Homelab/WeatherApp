<script lang="ts">
	import * as Dialog from '$/lib/components/ui/dialog';
	import { closeDialog, dialog } from '../state.svelte';
	import { Button } from './ui/button';
</script>

<Dialog.Root bind:open={dialog.opened}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>{dialog.title}</Dialog.Title>
			<Dialog.Description>
				{dialog.description}
			</Dialog.Description>
		</Dialog.Header>
		<Dialog.Footer>
			<Button onclick={closeDialog}>Ok</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
